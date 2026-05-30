use core::fmt::Display;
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
#[expect(clippy::exhaustive_structs, reason = "this is part of the public API")]
pub struct ProcMacroError;

impl Diagnostic for ProcMacroError {
    fn emit_error<S, T>(&mut self, span: S, message: T)
    where
        S: Spanned,
        T: Display,
    {
        proc_macro_error::emit_error!(span.span(), message);
    }

    fn checkpoint(&mut self) {
        // TODO: adapt new behaviour
        proc_macro_error::abort_if_dirty();
    }
}
