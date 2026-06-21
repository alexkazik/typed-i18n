pub(crate) mod attributes;
pub(crate) mod builder;
pub(crate) mod parameters;
pub(crate) mod parser;

use crate::attribute::builder::{BuilderVariant, InputConversion, InputVariant, StrConversion};
use proc_macro2::{Ident, Span};
use syn::Type;

#[expect(
    clippy::partial_pub_fields,
    reason = "parameters should be publicly accessible"
)]
pub struct Attributes {
    builders: Vec<Builder>,
    pub parameters: Parameters,
}

impl Attributes {
    pub(crate) fn builders(&self) -> &[Builder] {
        &self.builders
    }
}

pub(crate) struct Builder {
    builder_type: Type,
    builder_variant: BuilderVariant,
    input_conversion: InputConversion,
    input_ident: Ident,
    input_variant: InputVariant,
    prefix: Option<String>,
    span: Span,
    str_conversion: StrConversion,
}

impl Builder {
    pub(crate) fn span(&self) -> Span {
        self.span
    }

    pub(crate) fn builder_variant(&self) -> BuilderVariant {
        self.builder_variant
    }

    pub(crate) fn builder_type(&self) -> &Type {
        &self.builder_type
    }

    pub(crate) fn prefix(&self) -> Option<&str> {
        self.prefix.as_deref()
    }

    pub(crate) fn str_conversion(&self) -> StrConversion {
        self.str_conversion
    }

    pub(crate) fn input_ident(&self) -> &Ident {
        &self.input_ident
    }

    pub(crate) fn input_variant(&self) -> InputVariant {
        self.input_variant
    }

    pub(crate) fn input_conversion(&self) -> InputConversion {
        self.input_conversion
    }
}

#[non_exhaustive]
pub struct Parameters {
    pub filename: String,
    pub global: Option<Global>,
    pub ignore_languages: Vec<String>,
    /// Used for joining key parts in serde tree input.
    pub separator: String,
    pub span: Span,
}

#[derive(Copy, Clone)]
#[non_exhaustive]
pub enum Global {
    Atomic,
}

impl Parameters {
    /// Simplified function to create new parameters.
    ///
    /// * `filename` and `separator` is used
    /// * `global` is None
    /// * `ignore_languages` is an empty vector
    /// * `span` is `Span::call_site()`
    #[must_use]
    pub fn new(filename: &str, separator: &str) -> Self {
        Self {
            filename: filename.to_owned(),
            global: None,
            ignore_languages: Vec::new(),
            separator: separator.to_owned(),
            span: Span::call_site(),
        }
    }

    #[must_use]
    pub fn is_ignored_language(&self, lang: &str) -> bool {
        self.ignore_languages == ["*"] || self.ignore_languages.iter().any(|l| l == lang)
    }
}
