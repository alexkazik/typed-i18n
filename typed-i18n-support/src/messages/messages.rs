use crate::attribute::Parameters;
use crate::diagnostic::{Diagnostic, Simulated};
use crate::languages::Languages;
use crate::messages::lrc::parse_lrc;
use crate::messages::message::Message;
use crate::messages::raw::{RawMessages, parse_values};
#[cfg(any(feature = "yaml", feature = "json"))]
use crate::messages::serde::{SerdeInput, parse_serde};
use alloc::borrow::Cow;
use indexmap::IndexMap;
use proc_macro2::Span;
use std::ffi::OsStr;
use std::path::Path;

#[cfg_attr(any(feature = "yaml", feature = "json"), derive(::serde::Serialize))]
pub struct Messages<'a> {
    _version: usize,
    #[cfg_attr(any(feature = "yaml", feature = "json"), serde(flatten))]
    inner: IndexMap<Cow<'a, str>, Message<'a>>,
}

impl<'a, 'b: 'a> IntoIterator for &'b Messages<'a> {
    type Item = (&'a str, &'b Message<'a>);
    type IntoIter = MessagesIter<'a, 'b>;
    fn into_iter(self) -> Self::IntoIter {
        MessagesIter {
            inner: self.inner.iter(),
        }
    }
}

impl<'a> Messages<'a> {
    #[must_use]
    pub(crate) fn new(inner: IndexMap<Cow<'a, str>, Message<'a>>) -> Self {
        Self { _version: 2, inner }
    }

    /// Simplified function to run the parser, will result in an error if any diagnostics are emitted.
    ///
    /// # Errors
    ///
    /// Returns a list of errors if any occur.
    pub fn run_parse(
        parameters: &Parameters,
        languages: &Languages,
        content: &'a str,
    ) -> Result<Self, Vec<String>> {
        Simulated::run(|diagnostic| {
            Self::parse(
                diagnostic,
                Span::call_site(),
                parameters,
                languages,
                content,
            )
        })
    }

    #[must_use]
    pub fn parse<D>(
        diagnostic: &mut D,
        span: Span,
        parameters: &Parameters,
        languages: &Languages,
        content: &'a str,
    ) -> Self
    where
        D: Diagnostic,
    {
        let raw = match Path::new(&parameters.filename)
            .extension()
            .and_then(OsStr::to_str)
        {
            Some("lrc") => parse_lrc(diagnostic, span, content),
            Some("yaml") => {
                #[cfg(feature = "yaml")]
                {
                    match serde_yaml::from_str::<SerdeInput>(content) {
                        Ok(key_map) => {
                            parse_serde(diagnostic, span, &parameters.separator, key_map)
                        }
                        Err(err) => {
                            diagnostic.emit_error(span, format!("Invalid YAML format, {err}"));
                            RawMessages::default()
                        }
                    }
                }
                #[cfg(not(feature = "yaml"))]
                {
                    diagnostic
                        .emit_error(span, "YAML format is disabled, please enable feature yaml");
                    RawMessages::default()
                }
            }
            Some("json") => {
                #[cfg(feature = "json")]
                {
                    match serde_json::from_str::<SerdeInput>(content) {
                        Ok(key_map) => {
                            parse_serde(diagnostic, span, &parameters.separator, key_map)
                        }
                        Err(err) => {
                            diagnostic.emit_error(span, format!("Invalid JSON format, {err}"));
                            RawMessages::default()
                        }
                    }
                }
                #[cfg(not(feature = "json"))]
                {
                    diagnostic
                        .emit_error(span, "JSON format is disabled, please enable feature json");
                    RawMessages::default()
                }
            }
            Some(ext) => {
                diagnostic.emit_error(span, format!("Unsupported file extension {ext:?}"));
                RawMessages::default()
            }
            None => {
                diagnostic.emit_error(
                    span,
                    format!("No file extension on {:?}", parameters.filename),
                );
                RawMessages::default()
            }
        };
        diagnostic.should_abort_if_dirty();
        parse_values(diagnostic, span, parameters, raw, languages)
    }

    #[must_use]
    pub fn iter<'b>(&'b self) -> MessagesIter<'a, 'b>
    where
        'b: 'a,
    {
        self.into_iter()
    }
}

pub struct MessagesIter<'a, 'b> {
    #[expect(clippy::absolute_paths, reason = "there are many Iter")]
    inner: indexmap::map::Iter<'b, Cow<'a, str>, Message<'a>>,
}

impl<'a, 'b: 'a> Iterator for MessagesIter<'a, 'b> {
    type Item = (&'a str, &'b Message<'a>);

    fn next(&mut self) -> Option<Self::Item> {
        self.inner.next().map(|(k, v)| (k.as_ref(), v))
    }
}
