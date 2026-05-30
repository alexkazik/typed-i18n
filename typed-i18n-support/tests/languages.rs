#![expect(
    clippy::allow_attributes_without_reason,
    clippy::tests_outside_test_module
)]

mod common;

use crate::common::Common;
use typed_i18n_support::diagnostic::Simulated;
use typed_i18n_support::languages::{Language, Languages, RawLanguages};

// all this tests are independent of the format

#[test]
fn no_languages() {
    Simulated::run(
        |diagnostic| {
            let _: Languages = RawLanguages(vec![]).into(diagnostic, Common::span());
        },
        &["Span: no languages found"],
    );
}

#[test]
fn duplicate_languages() {
    Simulated::run(
        |diagnostic| {
            let _: Languages = RawLanguages(vec![
                Language::run_new("en", &[]),
                Language::run_new("en", &[]),
            ])
            .into(diagnostic, Common::span());
        },
        &["Span: language defined twice"],
    );
}

#[test]
fn fallback_itself() {
    Simulated::run(
        |diagnostic| {
            let _: Languages = RawLanguages(vec![Language::run_new("en", &["en"])])
                .into(diagnostic, Common::span());
        },
        &["Span: fallback of itself"],
    );
}

#[test]
fn unknown_fallback() {
    Simulated::run(
        |diagnostic| {
            let _: Languages = RawLanguages(vec![Language::run_new("en", &["alien"])])
                .into(diagnostic, Common::span());
        },
        &["Span: unknown fallback: alien"],
    );
}
