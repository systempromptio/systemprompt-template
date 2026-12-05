//! Tests for the theme declaration crate, through its public API.

// Why: the helper modules unwrap and panic as the tests do; the lint table
// admits that only in test code, which this marks the whole binary as.
#![cfg(test)]

mod color_tests;
mod css_table_tests;
mod digest_tests;
mod extras_tests;
mod fixture;
mod layout_tests;
mod motion_css_tests;
mod motion_tokens_tests;
mod parity_vectors;
mod resolve_tests;
mod rune_vectors;
mod spring_tests;
mod style_tests;
mod validate_tests;
mod view_tokens_tests;
mod waiver_tests;
