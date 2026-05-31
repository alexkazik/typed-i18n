use core::fmt::{self, Debug, Display, Formatter};
use syn::spanned::Spanned;

/// Simple Diagnostic trait for use in `proc_macro` and for testing.
pub trait Diagnostic {
    /// Emit an error.
    fn emit_error<S, T>(&mut self, span: S, message: T)
    where
        S: Spanned,
        T: Display;

    /// This should abort (i.e. panic) if an error did occur.
    ///
    /// But maybe not in a test case.
    fn should_abort_if_dirty(&mut self);
}

/// Simulated error diagnostics.
///
/// After the first abort no more messages are recorded.
///
/// Use the [`assert`] function to verify the expected result.
pub struct Simulated {
    aborted: bool,
    errors: Vec<String>,
}

impl Simulated {
    /// Create a new instance.
    #[expect(
        clippy::new_without_default,
        reason = "this should be the only way to create a new instance"
    )]
    #[must_use]
    pub fn new() -> Self {
        Self {
            aborted: false,
            errors: Vec::new(),
        }
    }

    /// Run a function and return a failure if any warnings/errors occurs.
    ///
    /// # Errors
    ///
    /// Returns a list of errors if any occur.
    #[inline]
    pub(crate) fn run<F, T>(f: F) -> Result<T, Vec<String>>
    where
        F: FnOnce(&mut Simulated) -> T,
    {
        let mut simulated = Self::new();
        let result = f(&mut simulated);
        if simulated.errors.is_empty() {
            Ok(result)
        } else {
            Err(simulated.errors)
        }
    }

    /// Assert that there are the specified warnings and errors.
    ///
    /// # Panics
    ///
    /// Panics if the expected errors do not match.
    pub fn assert(&self, errors: &[&str]) {
        assert_eq!(self.errors, errors, "Expected errors not satisfied");
    }
}

impl Debug for Simulated {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.debug_list().entries(self.errors.iter()).finish()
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

    fn should_abort_if_dirty(&mut self) {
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

    fn should_abort_if_dirty(&mut self) {
        proc_macro_error::abort_if_dirty();
    }
}
