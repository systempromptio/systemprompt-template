//! The motion audit (gates N1, U2 and U4): scripted flows driven headlessly
//! on Rune's virtual clock, in full and reduced motion, each failed on any
//! motion outside the only motion allowed (05-native-feel section 4.1,
//! Fluent's, N1) and on any signature moment of 4.2 drawn where the
//! environment or reduced motion turns it off,
//! on interruption at a quarter, half and three quarters of every
//! transition that runs longer than a cut (U2), and on commit time, mounts
//! and cold start against `extensions/ui/budgets.json` (U4).

pub mod allowed;
pub mod budgets;
pub mod drive;
pub mod error;
pub mod fixtures;
pub mod fixtures_fluent;
pub mod flow;
pub mod flows;
pub mod frame_flows;
pub mod motion;
pub mod report;
pub mod reverse;
pub mod sample;
pub mod talk_flows;
pub mod timing;

#[cfg(test)]
mod tests;

pub use flow::{Act, Audit, Flow, Reversible};
