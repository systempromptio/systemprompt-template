//! Tests for the product members of the device composition, through the
//! crate's public API.

// Why: the support modules unwrap and panic as the tests do; the lint table
// admits that only in test code, which this marks the whole binary as.
#![cfg(test)]

pub(crate) mod assembly;
mod brain;
mod drive;
mod notifications;
mod registration;
pub(crate) mod remote;
pub(crate) mod routines;
mod slack;
pub(crate) mod tls;
mod work;
