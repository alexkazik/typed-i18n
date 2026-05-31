use crate::attribute::parser::Parser;
use crate::attribute::{Global, Parameters};
use crate::diagnostic::Diagnostic;
use unicode_ident::is_xid_continue;

impl Parameters {
    pub(crate) fn parse<D>(diagnostic: &mut D, parser: &mut Parser) -> Option<Self>
    where
        D: Diagnostic,
    {
        if let Some((span, filename)) = parser.remove("filename") {
            let separator = parser
                .remove("separator")
                .map_or("_".to_owned(), |(sp, sep)| {
                    if sep.chars().all(is_xid_continue) {
                        sep
                    } else {
                        diagnostic.emit_error(sp, "the separator contains invalid characters");
                        "_".to_owned()
                    }
                });
            let global = parser.remove("global").and_then(|(sp, gl)| {
                if gl.as_str() == "atomic" {
                    Some(Global::Atomic)
                } else {
                    diagnostic.emit_error(sp, "the global is not known");
                    None
                }
            });
            let ignore_languages = parser
                .remove("ignore_languages")
                .or_else(|| parser.remove("ignore_language"));
            let ignore_languages = ignore_languages
                .as_ref()
                .map_or("", |(_, ls)| ls)
                .split(',')
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(ToOwned::to_owned)
                .collect::<Vec<_>>();
            parser.finish(diagnostic);
            Some(Parameters {
                filename,
                global,
                ignore_languages,
                separator,
                span,
            })
        } else {
            None
        }
    }
}
