use crate::attribute::parser::Parser;
use crate::attribute::{Attributes, Builder, Parameters};
use crate::diagnostic::Diagnostic;
use proc_macro2::Span;
use syn::Attribute;

impl Attributes {
    /// Parse Attributes.
    ///
    /// # Errors
    ///
    /// Returns an error if an unrecoverable error occurred.
    pub fn parse<D>(
        diagnostic: &mut D,
        span: Span,
        with_mixed_str: bool,
        attrs: Vec<Attribute>,
    ) -> Result<Self, (Span, String)>
    where
        D: Diagnostic,
    {
        let mut parameters = None;
        let mut builders = Vec::new();
        for a in attrs {
            if let Some(mut parser) = Parser::parse(diagnostic, a) {
                if let Some(p) = Parameters::parse(diagnostic, &mut parser) {
                    if parameters.is_some() {
                        diagnostic.emit_error(p.span, "duplicate parameters");
                    }
                    parameters = Some(p);
                } else if let Some(builder) =
                    Builder::parse(diagnostic, &mut parser, with_mixed_str)
                {
                    builders.push(builder);
                } else {
                    diagnostic.emit_error(parser.span(), "unsupported path");
                }
            }
        }

        match parameters {
            None => Err((span, "missing parameters".to_owned())),
            Some(parameters) => {
                if builders.is_empty() {
                    diagnostic.emit_error(span, "no builders specified");
                }

                diagnostic.checkpoint();

                Ok(Attributes {
                    builders,
                    parameters,
                })
            }
        }
    }
}
