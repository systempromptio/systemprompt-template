//! Integration coverage for the pool-backed halves of the web and MCP
//! extensions against a live Postgres: the jobs over a real directory tree
//! (markdown ingestion through core's content domain, orphan pruning), the
//! documentation enricher, the content-analytics job's rollups, and
//! construction of the bundled MCP server, and the messaging tables' own
//! constraints and migrations (installed alone on an empty database).
//!
//! Every test runs against its OWN throwaway database created on the server
//! named by `DATABASE_URL`, with the real extension schema installed, so the
//! shared application tables are never read, written, or truncated. The
//! database is dropped on completion, and each test self-skips when no test
//! database URL is configured.

#[cfg(test)]
mod conversation_judge;
#[cfg(test)]
mod fixtures;
#[cfg(test)]
mod jobs_context;
#[cfg(test)]
mod jobs_db;
#[cfg(test)]
mod jobs_usage;
#[cfg(test)]
mod mcp_cli;
#[cfg(test)]
mod mcp_dispatch;
#[cfg(all(test, unix))]
mod mcp_report_handler;
#[cfg(test)]
mod mcp_server;
#[cfg(test)]
mod messaging_authorship;
#[cfg(test)]
mod messaging_schema;
#[cfg(test)]
mod site_docs_db;
