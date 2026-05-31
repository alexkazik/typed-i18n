extern crate alloc;

use crate::Builder;
use alloc::borrow::{Cow, ToOwned as _};
use alloc::string::String;

impl Builder for String {
    type Output = String;

    #[inline]
    fn empty() -> Self::Output {
        String::new()
    }

    #[inline]
    fn const_str(i: &'static str) -> Self::Output {
        i.to_owned()
    }

    #[inline]
    fn new() -> Self {
        String::new()
    }

    #[inline]
    fn push_str(mut self, i: &str) -> Self {
        String::push_str(&mut self, i);
        self
    }

    #[inline]
    fn finish(self) -> String {
        self
    }
}

impl Builder for Cow<'static, str> {
    type Output = Cow<'static, str>;

    #[inline]
    fn const_str(i: &'static str) -> Self::Output {
        Cow::Borrowed(i)
    }

    #[inline]
    fn new() -> Self {
        Cow::Owned(String::new())
    }

    #[inline]
    fn push_str(self, i: &str) -> Self {
        match self {
            Cow::Borrowed(b) => {
                // this never happens due to `typed-i18n` calls, but could be otherwise
                let mut o = b.to_owned();
                String::push_str(&mut o, i);
                Cow::Owned(o)
            }
            Cow::Owned(mut o) => {
                String::push_str(&mut o, i);
                Cow::Owned(o)
            }
        }
    }

    #[inline]
    fn finish(self) -> Self::Output {
        self
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn check_unlikely_call() {
        assert_eq!(
            Cow::Borrowed("Hello ").push_str("you"),
            Cow::<'static, str>::Owned("Hello ".to_owned()).push_str("you")
        );
    }
}
