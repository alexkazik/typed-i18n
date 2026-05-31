#![cfg(feature = "alloc")]
#![expect(
    clippy::allow_attributes_without_reason,
    clippy::tests_outside_test_module
)]

extern crate alloc;

use crate::derive::Language;
use alloc::borrow::Cow;

mod derive {
    #![no_implicit_prelude]

    use ::alloc::string::String;
    use ::typed_i18n::TypedI18N;

    #[derive(Copy, Clone, TypedI18N)]
    #[typed_i18n(filename = "example.lrc")]
    #[typed_i18n(builder = "mixed_str", str_conversion = "as_ref")]
    pub enum Language {
        #[expect(dead_code)]
        De,
        En,
    }
}

#[test]
fn input_conversion_as_ref() {
    assert_eq!(
        Language::En.hello_you(Cow::Owned("you".to_owned())),
        "Hello you".to_owned()
    );
}
