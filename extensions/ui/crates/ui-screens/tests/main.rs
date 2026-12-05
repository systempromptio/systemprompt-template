//! Tests for the screen chrome models and their builders, through the
//! crate's public API.

// Why: the support module unwraps as the tests do; the lint table admits
// that only in test code, which this marks the whole binary as.
#![cfg(test)]

mod build;
mod models;
mod support;
