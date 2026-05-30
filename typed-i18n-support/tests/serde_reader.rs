#![cfg(any(feature = "json", feature = "yaml"))]
#![expect(
    clippy::allow_attributes_without_reason,
    clippy::let_underscore_must_use,
    clippy::needless_raw_strings,
    clippy::tests_outside_test_module
)]

mod common;

use crate::common::Common;
use typed_i18n_support::diagnostic::Simulated;
use typed_i18n_support::messages::Messages;

#[cfg(feature = "json")]
#[test]
fn bad_version() {
    Simulated::run(
        |diagnostic| {
            let _: Messages = Messages::parse(
                diagnostic,
                Common::span(),
                &Common::parameters_json(),
                &Common::languages_en_de(),
                r#"{"_version": 3, "hello": {"en": "Hello"} }"#,
            );
        },
        &["Span: _version is not 2"],
    );
}

#[cfg(feature = "json")]
#[test]
fn invalid_json() {
    Simulated::run(
        |diagnostic| {
            let _: Messages = Messages::parse(
                diagnostic,
                Common::span(),
                &Common::parameters_json(),
                &Common::languages_en_de(),
                r#"{"hello": {"en": 4} }"#,
            );
        },
        &[
            "Span: Invalid JSON format, data did not match any variant of untagged enum ObjectOrString at line 1 column 21",
        ],
    );
}

#[cfg(feature = "yaml")]
#[test]
fn invalid_yaml() {
    Simulated::run(
        |diagnostic| {
            let _: Messages = Messages::parse(
                diagnostic,
                Common::span(),
                &Common::parameters_yaml(),
                &Common::languages_en_de(),
                r#"
hello:
  en: 4
"#,
            );
        },
        &[
            "Span: Invalid YAML format, data did not match any variant of untagged enum ObjectOrString at line 2 column 1",
        ],
    );
}
