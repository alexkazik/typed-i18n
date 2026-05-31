use crate::diagnostic::Diagnostic;
use crate::messages::messages::Messages;
use crate::messages::raw::RawMessages;
use alloc::borrow::Cow;
use indexmap::IndexMap;
use proc_macro2::Span;

#[derive(serde::Deserialize)]
pub(crate) struct SerdeInput<'a> {
    #[serde(borrow, flatten)]
    inner: IndexMap<Cow<'a, str>, ObjectOrString<'a>>,
    #[serde(rename = "_version", default = "default_version")]
    version: usize,
}

fn default_version() -> usize {
    2
}

#[derive(serde::Deserialize)]
#[serde(untagged)]
enum ObjectOrString<'a> {
    Depth(IndexMap<Cow<'a, str>, Box<ObjectOrString<'a>>>),
    LangMap(IndexMap<Cow<'a, str>, Cow<'a, str>>),
}

impl<'a> ObjectOrString<'a> {
    fn into_outer<D>(
        self,
        diagnostic: &mut D,
        span: Span,
        separator: &str,
        result: &mut RawMessages<'a>,
        keys: &mut Vec<Cow<'a, str>>,
    ) where
        D: Diagnostic,
    {
        match self {
            ObjectOrString::LangMap(l) => {
                let key = if let [key] = keys.as_slice() {
                    key.clone()
                } else {
                    Cow::Owned(keys.join(separator))
                };
                if result.insert(key.clone(), (keys.clone(), l)).is_some() {
                    diagnostic.emit_error(
                        span,
                        format!(r#"duplicate key "{key}", created from {keys:?}"#),
                    );
                }
            }
            ObjectOrString::Depth(d) => {
                for (k, v) in d {
                    keys.push(k);
                    v.into_outer(diagnostic, span, separator, result, keys);
                    keys.pop();
                }
            }
        }
    }
}

pub(crate) fn parse_serde<'a, D>(
    diagnostic: &mut D,
    span: Span,
    separator: &str,
    key_map: SerdeInput<'a>,
) -> RawMessages<'a>
where
    D: Diagnostic,
{
    if key_map.version != 2 {
        diagnostic.emit_error(span, "_version is not 2");
    }
    let mut result = IndexMap::new();
    key_map.inner.into_iter().for_each(|(k, v)| {
        v.into_outer(diagnostic, span, separator, &mut result, &mut vec![k]);
    });

    result
}

#[derive(::serde::Serialize)]
#[serde(untagged)]
pub(super) enum MessagesTreeInner<'a> {
    Object(IndexMap<&'a str, Box<MessagesTreeInner<'a>>>),
    String(&'a str),
}

impl<'a> MessagesTreeInner<'a> {
    fn object(&mut self) -> Option<&mut IndexMap<&'a str, Box<MessagesTreeInner<'a>>>> {
        match self {
            MessagesTreeInner::Object(o) => Some(o),
            MessagesTreeInner::String(_) => None,
        }
    }
}

impl<'a> Messages<'a> {
    #[must_use]
    pub fn as_tree(&'a self) -> MessagesAsTree<'a> {
        let mut inner: IndexMap<&str, Box<MessagesTreeInner>> = IndexMap::new();
        for (_, m) in self {
            let mut ptr = &mut inner;
            for p in m.path() {
                match ptr
                    .entry(p.as_ref())
                    .or_insert_with(|| Box::new(MessagesTreeInner::Object(IndexMap::new())))
                    .object()
                {
                    Some(new_ptr) => ptr = new_ptr,
                    None => {
                        return MessagesAsTree {
                            _version: 0,
                            inner: MessagesTreeInner::Object(IndexMap::new()),
                        };
                    }
                }
            }
            for (l, mkl) in m.message_lines() {
                ptr.insert(l, Box::new(MessagesTreeInner::String(mkl.borrow_line())));
            }
        }

        MessagesAsTree {
            _version: 2,
            inner: MessagesTreeInner::Object(inner),
        }
    }
}

/// Helper to save the messages in tree form with serde.
#[cfg(any(feature = "yaml", feature = "json"))]
#[derive(::serde::Serialize)]
pub struct MessagesAsTree<'a> {
    _version: usize,
    #[serde(flatten)]
    inner: MessagesTreeInner<'a>,
}
