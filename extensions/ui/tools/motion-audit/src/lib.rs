//! The motion audit (gates U1, U2 and U4): scripted flows driven headlessly
//! on Rune's virtual clock, each scored for continuous motion (U1), for
//! interruption at a quarter, half and three quarters of every reversible
//! transition (U2), and for commit time, mounts and cold start against
//! `extensions/ui/budgets.json` (U4).

pub mod budgets;
pub mod drive;
pub mod error;
pub mod fixtures;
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
