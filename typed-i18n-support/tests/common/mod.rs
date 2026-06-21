#![allow(dead_code)]
#![expect(clippy::allow_attributes_without_reason)]

use proc_macro2::Span;
use typed_i18n_support::attribute::Parameters;
use typed_i18n_support::diagnostic::Simulated;
use typed_i18n_support::languages::{Language, Languages, RawLanguages};

pub struct Common;

impl Common {
    pub fn span() -> Span {
        Span::call_site()
    }

    pub fn languages_en_de() -> Languages {
        Simulated::run(
            |diagnostic| {
                RawLanguages(vec![Language::new("en", &[]), Language::new("de", &[])])
                    .into(diagnostic, Span::call_site())
            },
            &[],
        )
    }

    pub fn parameters_lrc() -> Parameters {
        Parameters::new("_.lrc", "_")
    }

    #[cfg(feature = "json")]
    pub fn parameters_json() -> Parameters {
        Parameters::new("_.json", "_")
    }

    #[cfg(feature = "yaml")]
    pub fn parameters_yaml() -> Parameters {
        Parameters::new("_.yaml", "_")
    }
}
