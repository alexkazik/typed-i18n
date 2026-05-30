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

#[test]
fn duplicate_key1() {
    Simulated::run(
        |diagnostic| {
            let _: Messages = Messages::parse(
                diagnostic,
                Common::span(),
                &Common::parameters_lrc(),
                &Common::languages_en_de(),
                r#"
# hello
en Hello
# hello
en Hello
"#,
            );
        },
        &["Span: duplicate key hello at line 3"],
    );
}

#[test]
fn duplicate_key2() {
    Simulated::run(
        |diagnostic| {
            let _: Messages = Messages::parse(
                diagnostic,
                Common::span(),
                &Common::parameters_lrc(),
                &Common::languages_en_de(),
                r#"
# hello
en Hello
# hello
en Hello
# world
en world
"#,
            );
        },
        &["Span: duplicate key hello at line 3"],
    );
}

#[test]
fn duplicate_language() {
    Simulated::run(
        |diagnostic| {
            let _: Messages = Messages::parse(
                diagnostic,
                Common::span(),
                &Common::parameters_lrc(),
                &Common::languages_en_de(),
                r#"
# hello
en Hello
en Hello
"#,
            );
        },
        &["Span: duplicate language en at line 3"],
    );
}

#[test]
fn value_without_key() {
    Simulated::run(
        |diagnostic| {
            let _: Messages = Messages::parse(
                diagnostic,
                Common::span(),
                &Common::parameters_lrc(),
                &Common::languages_en_de(),
                r#"
en Error
# hello
en Hello
"#,
            );
        },
        &["Span: value without key at line 1"],
    );
}
