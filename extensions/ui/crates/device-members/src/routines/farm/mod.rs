//! The cloud farm client: runs a routine in the farm and reads its runs.
//!
//! The farm is an MCP server behind the instance's Governance MCP proxy,
//! reached at `api/v1/mcp/<server>/mcp` for the server a [`FarmConfig`] names,
//! with the account's JWT ([`GovernedFarm`]). [`FarmClient`] calls its tools
//! (launch, list, read with transcript and result, cancel, answer a question,
//! mark viewed) over any [`FarmTransport`]; [`FarmRunWatch`] turns successive
//! listings into run events, and [`FakeFarm`] stands in for the farm in tests
//! and demos. Every failure is a [`FarmError`]: refused, unpaid, revoked or
//! unreachable.
//!
//! Copyright (c) systemprompt.io — Business Source License 1.1.
//! See <https://systemprompt.io> for licensing details.

mod client;
mod credentials;
mod error;
mod fake;
mod fake_runs;
mod ids;
mod rpc;
mod runs;
mod transport;
mod watch;
mod wire;

pub use client::{FarmClient, TaskListQuery, result_document};
pub use credentials::{CredentialSave, CredentialSaveError, CredentialTicket, upload_credential};
pub use error::{FarmError, FarmRefusalKind, UnreachableCause};
pub use fake::FakeFarm;
pub use ids::FarmAgentId;
pub use rpc::MCP_PROTOCOL;
pub use runs::{FARM_BACKEND, run_of, transcript_of};
pub use transport::{FarmArguments, FarmConfig, FarmRetryPolicy, FarmTransport, GovernedFarm};
pub use watch::{FarmRunEvent, FarmRunEventKind, FarmRunWatch};
pub use wire::{
    FarmFault, FarmFaultDetails, FarmLaunch, FarmLaunched, FarmLimits, FarmMcpServer,
    FarmPermissionMode, FarmQuestion, FarmResultDocument, FarmResultLink, FarmResultUsage,
    FarmRunPhase, FarmTask, FarmTaskPage, FarmTaskResult, FarmTaskState, FarmToolUse,
    FarmTranscriptMessage, FarmTranscriptPage, FarmUsage,
};
