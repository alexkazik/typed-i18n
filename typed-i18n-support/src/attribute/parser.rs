use crate::diagnostic::Diagnostic;
use alloc::collections::BTreeMap;
use proc_macro2::Span;
use syn::punctuated::Punctuated;
use syn::spanned::Spanned as _;
use syn::{Attribute, Expr, ExprLit, Lit, Meta, MetaNameValue, Path, PathArguments, Token};

pub(crate) const ATTRIBUTE_NAME: &str = "typed_i18n";

pub(crate) struct Parser {
    span: Span,
    values: BTreeMap<String, (Span, String)>,
}

impl Parser {
    pub(crate) fn parse<D>(diagnostic: &mut D, a: Attribute) -> Option<Parser>
    where
        D: Diagnostic,
    {
        if !a.path().is_ident(ATTRIBUTE_NAME) {
            return None;
        }

        let span = a.span();
        if let Meta::List(meta_list) = a.meta {
            let nested =
                match meta_list.parse_args_with(Punctuated::<Meta, Token![,]>::parse_terminated) {
                    Ok(nested) => nested,
                    Err(err) => {
                        diagnostic.emit_error(meta_list.span(), format!("meta parse error: {err}"));
                        return None;
                    }
                };
            let mut values = BTreeMap::new();
            for outer in nested {
                if let Meta::NameValue(MetaNameValue {
                    path,
                    value:
                        Expr::Lit(ExprLit {
                            lit: Lit::Str(lit), ..
                        }),
                    ..
                }) = outer
                {
                    if let Some((name, span_name)) = path_to_name_span(diagnostic, path) {
                        if values.insert(name, (span_name, lit.value())).is_some() {
                            diagnostic.emit_error(span_name, "duplicate name");
                        }
                    } else {
                        return None;
                    }
                } else {
                    diagnostic.emit_error(outer, "unsupported attribute type");
                    return None;
                }
            }

            Some(Parser { span, values })
        } else {
            diagnostic.emit_error(a.meta, "unsupported attribute type");
            None
        }
    }

    pub(crate) fn span(&self) -> Span {
        self.span
    }

    pub(crate) fn remove(&mut self, k: &str) -> Option<(Span, String)> {
        self.values.remove(k)
    }

    pub(crate) fn finish<D>(&mut self, diagnostic: &mut D)
    where
        D: Diagnostic,
    {
        for (s, _) in self.values.values() {
            diagnostic.emit_error(*s, "unsupported path");
        }
    }
}

fn path_to_name_span<D>(diagnostic: &mut D, path: Path) -> Option<(String, Span)>
where
    D: Diagnostic,
{
    if path.leading_colon.is_none() && path.segments.len() == 1 {
        #[expect(
            clippy::expect_used,
            clippy::unwrap_in_result,
            reason = "checked above"
        )]
        let first = path.segments.first().expect("checked above");
        if matches!(first.arguments, PathArguments::None) {
            return Some((first.ident.to_string(), path.span()));
        }
    }
    diagnostic.emit_error(path, "unsupported path");
    None
}
