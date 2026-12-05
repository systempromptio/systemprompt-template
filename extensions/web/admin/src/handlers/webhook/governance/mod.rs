//! Governance webhook: the four-stage decision pipeline invoked on every tool
//! call.
//!
//! Scope check, secret scan, blocklist, then rate limit. Every decision is
//! audited with a trace id whether it allows or denies.

mod authz;
mod decisions;
mod handler;
mod types;

pub(crate) use authz::govern_authz;
pub(crate) use decisions::list_governance_decisions;
pub(crate) use handler::{UnauthenticatedAuditGate, govern_tool_use};
