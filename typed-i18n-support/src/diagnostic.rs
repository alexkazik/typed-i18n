use core::fmt::Display;
use core::iter::once;
use proc_macro2::{Span, TokenStream};
use syn::spanned::Spanned;

/// Simple Diagnostic trait for use in `proc_macro` and for testing.
pub trait Diagnostic {
    /// Emit an error.
    fn emit_error<S, T>(&mut self, span: S, message: T)
    where
        S: Spanned,
        T: Display;

    /// Don't emit new errors if some have already been emitted.
    fn checkpoint(&mut self);
}

/// Simulated error diagnostics.
pub struct Simulated {
    aborted: bool,
    errors: Vec<String>,
}

impl Simulated {
    /// Run a simulation with diagnostics.
    ///
    /// # Panics
    ///
    /// Panics if the expected (given) and occurred errors are different.
    pub fn run<F, T>(f: F, errors: &[&str]) -> T
    where
        F: FnOnce(&mut Simulated) -> T,
    {
        let mut simulated = Self {
            aborted: false,
            errors: Vec::new(),
        };
        let result = f(&mut simulated);
        assert_eq!(
            simulated.errors, errors,
            "Simulated::run: The expected and occurred errors are different."
        );
        result
    }
}

impl Diagnostic for Simulated {
    fn emit_error<S, T>(&mut self, span: S, message: T)
    where
        S: Spanned,
        T: Display,
    {
        if !self.aborted {
            self.errors.push(format!("{:?}: {message}", span.span()));
        }
    }

    fn checkpoint(&mut self) {
        if !self.errors.is_empty() {
            self.aborted = true;
        }
    }
}

/// Diagnostics with the crate `proc_macro_error`.
pub struct ProcMacroError {
    aborted: bool,
    errors: TokenStream,
}

impl ProcMacroError {
    /// Run the proc macro with diagnostics.
    #[must_use]
    #[inline]
    pub fn run<F>(f: F) -> TokenStream
    where
        F: FnOnce(&mut ProcMacroError) -> Result<TokenStream, (Span, String)>,
    {
        let mut diagnostic = Self {
            aborted: false,
            errors: TokenStream::new(),
        };

        match f(&mut diagnostic) {
            Ok(mut result) => {
                result.extend(once(diagnostic.errors));
                result
            }
            Err((span, message)) => {
                diagnostic.emit_error(span, message);
                diagnostic.errors
            }
        }
    }
}

impl Diagnostic for ProcMacroError {
    fn emit_error<S, T>(&mut self, span: S, message: T)
    where
        S: Spanned,
        T: Display,
    {
        if !self.aborted {
            use quote::ToTokens as _;

            proc_macro_error::Diagnostic::spanned(
                span.span(),
                proc_macro_error::Level::Error,
                message.to_string(),
            )
            .to_tokens(&mut self.errors);
        }
    }

    #[inline]
    fn checkpoint(&mut self) {
        if !self.errors.is_empty() {
            self.aborted = true;
        }
    }
}
