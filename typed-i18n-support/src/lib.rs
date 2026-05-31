#![warn(unused_crate_dependencies)]

//! Support crate for the derive macro for [typed-i18n](https://docs.rs/typed-i18n/latest/typed-i18n/).

extern crate alloc;

pub mod attribute;
pub mod diagnostic;
pub(crate) mod generator;
pub mod languages;
pub mod messages;
