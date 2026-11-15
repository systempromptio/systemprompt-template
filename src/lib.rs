//! systemprompt.io evaluation template.
//!
//! This crate re-exports the template's extensions; the binary composes them
//! into the reference composition in `main`.

pub use systemprompt::{cli, *};
pub use systemprompt_web_extension as web;
