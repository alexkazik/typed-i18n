#![expect(
    clippy::allow_attributes_without_reason,
    clippy::non_ascii_literal,
    clippy::tests_outside_test_module
)]

extern crate alloc;

use crate::common::{Element, Output};
use crate::derive::Language;
use alloc::borrow::Cow;

mod common;

mod derive {
    #![no_implicit_prelude]

    use crate::common::Tester;
    use ::alloc::string::String;
    use ::typed_i18n::TypedI18N;

    #[derive(Copy, Clone, TypedI18N)]
    #[typed_i18n(filename = "example.lrc")]
    #[typed_i18n(builder = "Tester<String>", input = "str", input_conversion = "as_ref")]
    pub enum Language {
        #[expect(dead_code)]
        De,
        En,
    }
}

#[test]
fn input_conversion_as_ref() {
    assert_eq!(
        Language::En.hello_you_w_icon("you", Cow::Owned("🤩".to_owned())),
        Output::Built(vec![
            Element::Const("Hello "),
            Element::String("you".to_owned()),
            Element::T("🤩".to_owned()),
        ])
    );
}
