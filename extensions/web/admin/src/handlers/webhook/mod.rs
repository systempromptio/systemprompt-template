//! Webhook intake from Claude Code and the governance plane.

pub(crate) mod governance;
mod helpers;
mod tracking;
#[cfg(feature = "agents")]
mod transcript;

pub(crate) use governance::{
    UnauthenticatedAuditGate, govern_authz, govern_tool_use, list_governance_decisions,
};
pub(crate) use tracking::track_statusline_event;
#[cfg(feature = "agents")]
pub(crate) use transcript::track_transcript_event;
