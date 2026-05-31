#![expect(
    clippy::allow_attributes_without_reason,
    clippy::tests_outside_test_module
)]

use crate::derive::Language;

mod derive {
    #![no_implicit_prelude]

    use ::typed_i18n::TypedI18N;

    #[derive(Copy, Clone, TypedI18N)]
    #[typed_i18n(filename = "example.lrc")]
    #[typed_i18n(builder = "static_str")]
    pub enum Language {
        De,
        En,
    }
}

#[test]
fn basic() {
    assert_eq!(Language::En.hello_world(), "Hello world");
    assert_eq!(Language::De.hello_world(), "Hallo Welt");
}
