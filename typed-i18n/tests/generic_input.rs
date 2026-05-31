#![expect(
    clippy::allow_attributes_without_reason,
    clippy::tests_outside_test_module
)]

use crate::common::{Element, Output};
use crate::derive::Language;

mod common;

mod derive {
    #![no_implicit_prelude]

    use crate::common::Tester;
    use ::typed_i18n::TypedI18N;

    #[derive(Copy, Clone, TypedI18N)]
    #[typed_i18n(filename = "example.lrc")]
    #[typed_i18n(builder = "Tester<bool>", input = "_")]
    pub enum Language {
        #[expect(dead_code)]
        De,
        En,
    }
}

#[test]
fn generic_input() {
    assert_eq!(
        Language::En.hello_you_w_icon("you", false),
        Output::Built(vec![
            Element::Const("Hello "),
            Element::String("you".to_owned()),
            Element::T(false),
        ])
    );
}
