use crate::attribute::parser::Parser;
use crate::diagnostic::{Diagnostic, Simulated};
use convert_case::{Case, Casing as _};
use core::mem;
use core::slice::Iter;
use proc_macro2::Span;
use std::collections::HashSet;
use syn::spanned::Spanned as _;
use syn::{Data, Fields, Ident};

pub struct Languages(Vec<Language>);

impl Languages {
    pub fn iter(&self) -> Iter<'_, Language> {
        self.into_iter()
    }
}

impl<'a> IntoIterator for &'a Languages {
    type Item = &'a Language;
    type IntoIter = Iter<'a, Language>;
    fn into_iter(self) -> Self::IntoIter {
        self.0.iter()
    }
}

#[expect(clippy::exhaustive_structs, reason = "this is part of the public API")]
pub struct RawLanguages(pub Vec<Language>);

impl RawLanguages {
    pub fn iter(&self) -> Iter<'_, Language> {
        self.into_iter()
    }
}

impl<'a> IntoIterator for &'a RawLanguages {
    type Item = &'a Language;
    type IntoIter = Iter<'a, Language>;
    fn into_iter(self) -> Self::IntoIter {
        self.0.iter()
    }
}

#[non_exhaustive]
pub struct Language {
    pub default: bool,
    pub fallback: Vec<String>,
    pub ident: Ident,
    pub name: String,
}

impl Language {
    /// Simplified function to create a new language.
    #[must_use]
    pub fn run_new(name: &str, fallback: &[&str]) -> Language {
        Language {
            ident: Ident::new(&name.to_case(Case::Pascal), Span::call_site()),
            name: name.to_owned(),
            fallback: fallback.iter().copied().map(ToOwned::to_owned).collect(),
            default: false,
        }
    }
}

impl RawLanguages {
    pub fn parse<D>(diagnostic: &mut D, span_global: Span, data: Data) -> Self
    where
        D: Diagnostic,
    {
        if let Data::Enum(data) = data {
            let mut values = Vec::new();

            for v in data.variants {
                let span = v.span();
                if !matches!(v.fields, Fields::Unit) {
                    diagnostic.emit_error(span, "only unit field items are allowed");
                }
                let mut has_attr = false;
                let mut name = None;
                let mut fallback = Vec::new();
                let mut default = false;

                for a in v.attrs {
                    let a_span = a.span();
                    if let Some(mut parser) = Parser::parse(diagnostic, a) {
                        if has_attr {
                            diagnostic.emit_error(a_span, "duplicate variant attribute");
                        } else {
                            has_attr = true;
                            name = parser.remove("name").map(|l| l.1);
                            if let Some((_, f)) = parser.remove("fallback") {
                                fallback = f
                                    .split(|s: char| s.is_whitespace() || s == ',')
                                    .filter(|s| !s.is_empty())
                                    .map(ToOwned::to_owned)
                                    .collect();
                            }
                            if let Some((s, value)) = parser.remove("default") {
                                match value.as_str() {
                                    "true" => {
                                        default = true;
                                    }
                                    "false" => {}
                                    _ => diagnostic.emit_error(s, "unknown default value"),
                                }
                            }
                            parser.finish(diagnostic);
                        }
                    }
                }

                let name = name.unwrap_or_else(|| v.ident.to_string().to_case(Case::Snake));
                values.push(Language {
                    ident: v.ident,
                    name,
                    fallback,
                    default,
                });
            }

            if values.is_empty() {
                diagnostic.emit_error(span_global, "no variants found");
                diagnostic.should_abort_if_dirty();
            }

            RawLanguages(values)
        } else {
            diagnostic.emit_error(span_global, "only enums are supported");
            diagnostic.should_abort_if_dirty();

            RawLanguages(vec![])
        }
    }

    /// Simplified function to run the into conversion, will result in an error if any diagnostics are emitted.
    ///
    /// # Errors
    ///
    /// Returns a list of errors if any occur.
    pub fn run_into(self) -> Result<Languages, Vec<String>> {
        Simulated::run(|diagnostic| self.into(diagnostic, Span::call_site()))
    }

    pub fn into<D>(self, diagnostic: &mut D, span: Span) -> Languages
    where
        D: Diagnostic,
    {
        let mut languages = self.0;
        if languages.is_empty() {
            diagnostic.emit_error(span, "no languages found");
            diagnostic.should_abort_if_dirty();
        }
        let defaults = languages.iter().filter(|l| l.default).count();
        if defaults == 0 {
            if let Some(l) = languages.first_mut() {
                l.default = true;
            }
        } else if defaults > 1 {
            diagnostic.emit_error(span, "found more than one default language");
        } else {
            // found exactly one language -> everything ok
        }
        let names = languages.iter().map(|v| v.name.clone()).collect::<Vec<_>>();
        let mut seen_languages = HashSet::new();
        for v in &mut languages {
            if !seen_languages.insert(&v.name) {
                diagnostic.emit_error(v.ident.span(), "language defined twice");
            }
            let v_fallback = mem::take(&mut v.fallback);
            if v_fallback.contains(&v.name) {
                diagnostic.emit_error(v.ident.span(), "fallback of itself");
            }
            let (oks, errs) = v_fallback
                .into_iter()
                .filter(|f| f != &v.name)
                .partition::<Vec<_>, _>(|f| names.contains(f));
            for err in errs {
                diagnostic.emit_error(v.ident.span(), format!("unknown fallback: {err}"));
            }
            v.fallback.clear();
            v.fallback.push(v.name.clone());
            v.fallback.extend(oks);
            for name in &names {
                if !v.fallback.contains(name) {
                    v.fallback.push(name.clone());
                }
            }
        }
        Languages(languages)
    }
}

#[cfg(test)]
mod tests {
    use crate::languages::{Language, RawLanguages};

    #[test]
    fn raw_language_iter() {
        assert_eq!(
            RawLanguages(vec![Language::run_new("en", &[])])
                .iter()
                .map(|l| l.name.as_str())
                .collect::<Vec<_>>(),
            vec!["en"]
        );
    }
}
