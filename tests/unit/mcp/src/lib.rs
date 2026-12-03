//! Unit tests for the MCP extension crates' pure helpers:
//! - `systemprompt-mcp-agent`'s `filter_hallucinated_args` (CLI arg scrubbing)
//! - `systemprompt-mcp-agent`'s `systemprompt` tool contract (CLI and reporting
//!   tools, their input/output schema) and its error type's code / status /
//!   retryability
//! - the admin reporting tools' report and project-catalog shapes
//! - the typed analytics tools' inputs: defaults, clamps, and the exact CLI
//!   argv each builds
//! - the passthrough result bound: the overflow decision, the pointer sent in
//!   place of a stored oversize result, and the trimming fallback
//! - Gemini declarability of every listed tool's input schema
//! - `systemprompt-messaging`'s pure rules (DM pair key, body and channel-name
//!   limits, mentions, excerpts, how a message was posted, conversation modes,
//!   the members directory's visibility and cursor), its error's HTTP status /
//!   body and MCP error code, and its identifiers

#[cfg(test)]
mod filter_hallucinated_args;
#[cfg(test)]
mod gemini_schema;
#[cfg(test)]
mod messaging_authorship;
#[cfg(test)]
mod messaging_directory;
#[cfg(test)]
mod messaging_errors;
#[cfg(test)]
mod messaging_ids;
#[cfg(test)]
mod messaging_rules;
#[cfg(test)]
mod systemprompt_error;
#[cfg(test)]
mod systemprompt_tools;

#[cfg(test)]
mod admin_reports;
#[cfg(test)]
mod bounds;
#[cfg(test)]
mod typed_activity;
#[cfg(test)]
mod typed_inputs;
#[cfg(all(test, unix))]
mod typed_users_handler;
