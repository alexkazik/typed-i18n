#![cfg(feature = "json")]
#![expect(
    clippy::allow_attributes_without_reason,
    clippy::tests_outside_test_module
)]

use crate::common::Common;
use typed_i18n_support::diagnostic::Simulated;
use typed_i18n_support::messages::Messages;

mod common;

#[test]
fn serde_output() {
    let messages = Simulated::run(
        |diagnostic| {
            Messages::parse(
                diagnostic,
                Common::span(),
                &Common::parameters_json(),
                &Common::languages_en_de(),
                r#"{"hello": {"en": "Hello"} }"#,
            )
        },
        &[],
    );
    let flat = serde_json::to_string(&messages).expect("found serde_json errors");
    let tree = serde_json::to_string(&messages.as_tree()).expect("found serde_json errors");
    // the tree is still flat as the source is flat!
    assert_eq!(flat, tree);
}
