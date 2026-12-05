//! Tests for remote control on the desktop: what a phone may open, the
//! ledger and the desktop key, the wire shapes, and a scripted phone over an
//! in-memory relay, and the phase proof: a paired phone driving a desktop
//! session through the relay's real socket loop.

mod access_tests;
mod ledger_tests;
mod live_tests;
mod phase_proof;
mod phase_support;
mod relay_mobile;
mod relay_served;
mod relay_store;
pub(crate) mod support;
mod tunnel_tests;
mod turns_tests;
mod wire_tests;
