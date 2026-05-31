use crate::attribute::Parameters;
use crate::diagnostic::Diagnostic;
use crate::languages::Languages;
use crate::messages::message::Message;
use crate::messages::message_line::MessageLine;
use crate::messages::messages::Messages;
use crate::messages::param_type::ParamType;
use crate::messages::piece::Piece;
use alloc::borrow::Cow;
use indexmap::IndexMap;
use proc_macro2::{Ident, Span};
use std::collections::HashSet;

// #[expect(clippy::type_complexity, reason = "no public api")]
pub(crate) type RawMessages<'a> =
    IndexMap<Cow<'a, str>, (Vec<Cow<'a, str>>, IndexMap<Cow<'a, str>, Cow<'a, str>>)>;

pub(crate) fn parse_values<'b, D>(
    diagnostic: &mut D,
    span: Span,
    parameters: &Parameters,
    messages: RawMessages<'b>,
    languages: &Languages,
) -> Messages<'b>
where
    D: Diagnostic,
{
    let inner = messages
        .into_iter()
        .filter_map(|(k, (path, v))| {
            parse_message(diagnostic, span, parameters, languages, k, path, v)
        })
        .collect::<IndexMap<_, _>>();
    if inner.is_empty() {
        diagnostic.emit_error(span, "no messages found");
        diagnostic.should_abort_if_dirty();
    }
    Messages::new(inner)
}

fn parse_message<'b, D>(
    diagnostic: &mut D,
    span: Span,
    parameters: &Parameters,
    languages: &Languages,
    k: Cow<'b, str>,
    path: Vec<Cow<'b, str>>,
    v: IndexMap<Cow<'b, str>, Cow<'b, str>>,
) -> Option<(Cow<'b, str>, Message<'b>)>
where
    D: Diagnostic,
{
    let mut v_new = IndexMap::new();
    let mut params = Vec::new();
    for (lang, msg) in v {
        if !languages.iter().any(|l| l.name == lang) {
            if !parameters.is_ignored_language(lang.as_ref()) {
                diagnostic.emit_error(
                    span,
                    format!("language {lang} is in the file (key {k}) but not the enum"),
                );
            }
            continue;
        }
        let msg_line = MessageLine::build(msg, |msg| {
            let pieces = parse_value(diagnostic, span, &k, &lang, msg);
            for p in &pieces {
                match *p {
                    Piece::Text(_) => {}
                    Piece::Param(p_name, p_type) => {
                        if let Some((_, old_p_type)) = params.iter().find(|(x, _)| *x == p_name) {
                            if p_type != *old_p_type {
                                diagnostic.emit_error(
                                    span,
                                    format!(
                                        "mismatching types for parameter {p_name} in key {lang}"
                                    ),
                                );
                            }
                        } else {
                            params.push((p_name.to_owned(), p_type));
                        }
                    }
                }
            }
            pieces
        });

        v_new.insert(lang, msg_line);
    }
    if v_new.is_empty() {
        diagnostic.emit_error(span, format!("key {k} has no values"));
        None
    } else {
        Some((k, Message::new(path, params, v_new)))
    }
}

fn parse_value<'b, D>(
    diagnostic: &mut D,
    span: Span,
    k: &str,
    lang: &str,
    msg_str: &'b str,
) -> Vec<Piece<'b>>
where
    D: Diagnostic,
{
    let mut r = Vec::new();
    let mut t_params = HashSet::new();
    let msg = msg_str.as_bytes();
    let mut pos = 0;
    let mut start = 0;
    let mut in_param = false;
    let mut param_type = ParamType::Str;
    let mut has_error = false;

    while pos < msg.len() {
        #[expect(
            clippy::indexing_slicing,
            reason = "it's constrained by the loop and thus safe"
        )]
        if pos + 1 < msg.len() && (msg[pos] == b'%' || msg[pos] == b'*') && msg[pos + 1] == b'{' {
            if in_param {
                has_error = true;
                pos += 2;
            } else {
                if pos > start {
                    #[expect(
                        clippy::string_slice,
                        reason = "this is safe because it's only cut on ascii chars"
                    )]
                    r.push(Piece::Text(&msg_str[start..pos]));
                }
                in_param = true;
                param_type = if msg[pos] == b'%' {
                    ParamType::Str
                } else {
                    ParamType::Typed
                };
                pos += 2;
                start = pos;
            }
        } else if msg[pos] == b'}' && in_param {
            #[expect(
                clippy::string_slice,
                reason = "this is safe because it's only cut on ascii chars"
            )]
            let p_name = &msg_str[start..pos];
            if syn::parse_str::<Ident>(p_name).is_err() {
                diagnostic.emit_error(
                    span,
                    format!(r#"invalid parameter name "{p_name}" in {k}.{lang}"#),
                );
            } else if !t_params.insert(p_name) {
                diagnostic.emit_error(
                    span,
                    format!(r#"duplicate use of a typed parameter: "{p_name}" in key {k}.{lang}"#),
                );
            } else {
                r.push(Piece::Param(p_name, param_type));
            }
            in_param = false;
            pos += 1;
            start = pos;
        } else {
            pos += 1;
        }
    }

    if in_param {
        has_error = true;
    } else if pos > start {
        #[expect(
            clippy::string_slice,
            reason = "this is safe because it's only cut on ascii chars"
        )]
        r.push(Piece::Text(&msg_str[start..pos]));
    } else {
        // No need to add the empty slice
    }

    if has_error {
        diagnostic.emit_error(span, format!("parse error in {k}.{lang}"));
    }

    r
}
