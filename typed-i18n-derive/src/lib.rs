#![warn(missing_docs, unused_crate_dependencies)]

//! Derive macro for [typed-i18n](https://docs.rs/typed-i18n/latest/typed-i18n/).

use std::path::PathBuf;
use std::{env, fs};
use syn::spanned::Spanned as _;
use syn::{DeriveInput, parse_macro_input};
use typed_i18n_support::attribute::Attributes;
use typed_i18n_support::diagnostic::{Diagnostic, ProcMacroError};
use typed_i18n_support::languages::RawLanguages;
use typed_i18n_support::messages::Messages;

/// Macro to convert a language file and an enum into a type safe i18n system.
#[proc_macro_derive(TypedI18N, attributes(typed_i18n))]
pub fn typed_i18n(item: proc_macro::TokenStream) -> proc_macro::TokenStream {
    let input = parse_macro_input!(item as DeriveInput);

    ProcMacroError::run(|diagnostic| derive(input, diagnostic)).into()
}

fn derive<D>(
    input: DeriveInput,
    diagnostic: &mut D,
) -> Result<proc_macro2::TokenStream, (proc_macro2::Span, String)>
where
    D: Diagnostic,
{
    let span = input.span();
    let with_mixed_str = cfg!(feature = "alloc");
    let attributes = Attributes::parse(diagnostic, span, with_mixed_str, input.attrs)?;

    let file_path = {
        #[expect(clippy::map_err_ignore, reason = "The error message is not helpful.")]
        let mut path = PathBuf::from(env::var("CARGO_MANIFEST_DIR_OVERRIDE").or(env::var("CARGO_MANIFEST_DIR")).map_err(|_| {
            (
                span,
                "Unable to get the cargo manifest directory (environment variable CARGO_MANIFEST_DIR or CARGO_MANIFEST_DIR_OVERRIDE)".to_owned(),
            )
        })?);
        path.push(&attributes.parameters.filename);
        path
    };

    let contents = fs::read_to_string(&file_path).map_err(|e| {
        (
            span,
            format!("Error reading file {}: {e}", file_path.display()),
        )
    })?;

    let languages = RawLanguages::parse(diagnostic, span, input.data);

    let languages = languages.into(diagnostic, span);

    let messages = Messages::parse(
        diagnostic,
        span,
        &attributes.parameters,
        &languages,
        &contents,
    );

    let file_path_str = file_path.to_str().ok_or_else(|| {
        (
            span,
            format!(
                "path to file contains invalid unicode: {}",
                file_path.display()
            ),
        )
    })?;

    Ok(attributes.generate(
        diagnostic,
        &input.vis,
        &input.ident,
        file_path_str,
        &languages,
        &messages,
    ))
}
