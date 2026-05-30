#![expect(
    clippy::allow_attributes_without_reason,
    clippy::let_underscore_must_use,
    clippy::needless_raw_strings,
    clippy::tests_outside_test_module
)]

mod common;

use crate::common::Common;
use typed_i18n_support::attribute::Parameters;
use typed_i18n_support::diagnostic::Simulated;
use typed_i18n_support::messages::Messages;

// all this tests are independent of the format

#[test]
fn no_extension() {
    Simulated::run(
        |diagnostic| {
            let _: Messages = Messages::parse(
                diagnostic,
                Common::span(),
                &Parameters::run_new("_", "_"),
                &Common::languages_en_de(),
                "",
            );
        },
        &["Span: No file extension on \"_\""],
    );
}

#[test]
fn unknown_extension() {
    Simulated::run(
        |diagnostic| {
            let _: Messages = Messages::parse(
                diagnostic,
                Common::span(),
                &Parameters::run_new("_._", "_"),
                &Common::languages_en_de(),
                "",
            );
        },
        &["Span: Unsupported file extension \"_\""],
    );
}

#[test]
fn no_messages() {
    Simulated::run(
        |diagnostic| {
            let _: Messages = Messages::parse(
                diagnostic,
                Common::span(),
                &Common::parameters_lrc(),
                &Common::languages_en_de(),
                r#""#,
            );
        },
        &["Span: no messages found"],
    );
}

#[test]
fn language_warning() {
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
unk Hello
"#,
            );
        },
        &["Span: language unk is in the file (key hello) but not the enum"],
    );
}

#[test]
fn language_ignored() {
    let mut parameters = Common::parameters_lrc();
    parameters.ignore_languages = vec!["unk".into()];
    let _: Messages = Simulated::run(
        |diagnostic| {
            Messages::parse(
                diagnostic,
                Common::span(),
                &parameters,
                &Common::languages_en_de(),
                r#"
# hello
en Hello
unk Hello
"#,
            )
        },
        &[],
    );
}

#[test]
fn language_ignored_all() {
    let mut parameters = Common::parameters_lrc();
    parameters.ignore_languages = vec!["*".into()];
    let _: Messages = Simulated::run(
        |diagnostic| {
            Messages::parse(
                diagnostic,
                Common::span(),
                &parameters,
                &Common::languages_en_de(),
                r#"
# hello
en Hello
unk Hello
"#,
            )
        },
        &[],
    );
}

#[test]
fn language_warning_no_windcard() {
    Simulated::run(
        |diagnostic| {
            let mut parameters = Common::parameters_lrc();
            parameters.ignore_languages = vec!["u*".into()];
            let _: Messages = Messages::parse(
                diagnostic,
                Common::span(),
                &parameters,
                &Common::languages_en_de(),
                r#"
# hello
en Hello
unk Hello
"#,
            );
        },
        &["Span: language unk is in the file (key hello) but not the enum"],
    );
}

#[test]
fn mismatching_types() {
    Simulated::run(
        |diagnostic| {
            let _: Messages = Messages::parse(
                diagnostic,
                Common::span(),
                &Common::parameters_lrc(),
                &Common::languages_en_de(),
                r#"
# hello
en Hello %{name}
de Hallo *{name}
"#,
            );
        },
        &["Span: mismatching types for parameter name in key de"],
    );
}

#[test]
fn duplicate_typed_parameter() {
    Simulated::run(
        |diagnostic| {
            let _: Messages = Messages::parse(
                diagnostic,
                Common::span(),
                &Common::parameters_lrc(),
                &Common::languages_en_de(),
                r#"
# hello
en Hello *{name}/*{name}
"#,
            );
        },
        &["Span: duplicate use of a typed parameter: \"name\" in key hello.en"],
    );
}

#[test]
fn key_without_values() {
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
# world
"#,
            );
        },
        &["Span: key world has no values"],
    );
}

#[test]
fn parse_error1() {
    Simulated::run(
        |diagnostic| {
            let _: Messages = Messages::parse(
                diagnostic,
                Common::span(),
                &Common::parameters_lrc(),
                &Common::languages_en_de(),
                r#"
# hello
en Hello %{
"#,
            );
        },
        &["Span: parse error in hello.en"],
    );
}

#[test]
fn parse_error2() {
    Simulated::run(
        |diagnostic| {
            let _: Messages = Messages::parse(
                diagnostic,
                Common::span(),
                &Common::parameters_lrc(),
                &Common::languages_en_de(),
                r#"
# hello
en Hello %{ %{
"#,
            );
        },
        &["Span: parse error in hello.en"],
    );
}
