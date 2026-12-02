//! Typed admin-analytics tools over the `systemprompt` CLI.
//!
//! The free-form `systemprompt` tool takes one command string, so a model has
//! to discover flags by trial: a production session spent fifteen calls on
//! `--help`, invented `--until` and `--export`, never found the `--user`
//! filter that existed, and then pulled a 400 KB audit it could not read.
//! These tools carry the flags in their JSON schema instead, page with
//! a cursor or offset, and bound what comes back. They shell out to the same
//! CLI as the passthrough so auth-token forwarding, remote routing, access
//! audit and the reporting-privacy projection are unchanged.
//!
//! Every input is a flat struct: `String` fields default to `""` and integer
//! fields to a number, never `Option`, because schemars renders an `Option`
//! as a type list and Gemini refuses a function declaration that holds one.

mod activity;
mod conversation_audit;
mod inputs;
mod request_log;
mod usage_by_user;
mod users;

pub use activity::{ConversationList, UserActivity};
pub use conversation_audit::ConversationAudit;
pub use inputs::{
    ConversationAuditInput, ConversationListInput, RequestLogInput, UsageByUserInput,
    UserActivityInput, UsersInput,
};
pub use request_log::RequestLog;
pub use usage_by_user::UsageByUser;
pub use users::Users;

#[doc(hidden)]
pub use activity::{conversation_list_command, user_activity_command, window_bound};
#[doc(hidden)]
pub use conversation_audit::command as conversation_audit_command;
#[doc(hidden)]
pub use request_log::command as request_log_command;
#[doc(hidden)]
pub use usage_by_user::command as usage_by_user_command;
#[doc(hidden)]
pub use users::command as users_command;

use crate::cli::{self, CliLocation};
use crate::reports::{failure, invalid, normalize_cli, with_dollar_siblings};
use rmcp::ErrorData;
use schemars::JsonSchema;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
// JSON: rows are the CLI's own row objects, heterogeneous by command.
use serde_json::Value;
use std::collections::BTreeMap;
use std::future::Future;
use std::marker::PhantomData;
use systemprompt::extension::mcp::{McpOutputSchema, McpToolHandler};
use systemprompt::identifiers::McpExecutionId;
use systemprompt::models::execution::context::RequestContext;

/// A read-only admin tool that answers by running `systemprompt` CLI commands
/// with the caller's token; [`CliTool`] serves it as an MCP tool.
pub trait CliCommand {
    type Input: DeserializeOwned + JsonSchema + Send;
    type Output: Serialize + JsonSchema + McpOutputSchema + Send;
    const NAME: &'static str;
    const DESCRIPTION: &'static str;

    fn run(
        input: Self::Input,
        cli: &CliLocation,
        token: &str,
    ) -> impl Future<Output = Result<(Self::Output, String), ErrorData>> + Send;
}

/// The MCP tool handler for one [`CliCommand`], bound to a CLI and a token.
#[derive(Debug)]
pub struct CliTool<'a, T> {
    cli: &'a CliLocation,
    token: &'a str,
    command: PhantomData<fn() -> T>,
}

impl<'a, T: CliCommand> CliTool<'a, T> {
    #[must_use]
    pub const fn new(cli: &'a CliLocation, token: &'a str) -> Self {
        Self {
            cli,
            token,
            command: PhantomData,
        }
    }
}

impl<T: CliCommand> McpToolHandler for CliTool<'_, T> {
    type Input = T::Input;
    type Output = T::Output;
    fn tool_name(&self) -> &'static str {
        T::NAME
    }
    fn description(&self) -> &'static str {
        T::DESCRIPTION
    }
    fn read_only(&self) -> bool {
        true
    }
    async fn handle(
        &self,
        input: T::Input,
        _context: &RequestContext,
        _execution: &McpExecutionId,
    ) -> Result<(T::Output, String), ErrorData> {
        T::run(input, self.cli, self.token).await
    }
}

pub const MAX_PAGE: u16 = 100;

// Why: rows are ~1 KB of JSON each and a host folds the whole result into the
// model's context (pretty-printed for clients without structured content),
// so a row count alone is no bound: 200 wide request rows filled most of a
// 200k-token window. Past this serialized size trailing rows are dropped and
// the page ends early with a cursor to the rest.
pub const MAX_OUTPUT_BYTES: usize = 48 * 1024;

const MICRODOLLARS_SUFFIX: &str = "_microdollars";

/// One page of rows from a CLI list command, with what a caller needs to ask
/// for the next one.
#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct PagedOutput {
    pub command: String,
    pub columns: Vec<String>,
    pub rows: Vec<BTreeMap<String, Value>>,
    pub returned: usize,
    pub truncated: bool,
    pub next_cursor: String,
    pub hint: String,
}

impl PagedOutput {
    #[must_use]
    pub fn new(command: String, rows: Vec<Value>) -> Self {
        let rows: Vec<BTreeMap<String, Value>> = rows
            .into_iter()
            .map(|row| match row {
                Value::Object(map) => without_raw_costs(map.into_iter().collect()),
                other => BTreeMap::from([("value".to_owned(), other)]),
            })
            .collect();
        let columns = rows
            .iter()
            .flat_map(|row| row.keys().cloned())
            .collect::<std::collections::BTreeSet<_>>()
            .into_iter()
            .collect();
        Self {
            command,
            columns,
            returned: rows.len(),
            rows,
            truncated: false,
            next_cursor: String::new(),
            hint: String::new(),
        }
    }

    pub fn fit_to_budget(&mut self, max_bytes: usize) -> usize {
        let received = self.rows.len();
        while !self.rows.is_empty() && self.wire_bytes() > max_bytes {
            let keep = self.rows.len() * 3 / 4;
            self.rows.truncate(keep);
            self.returned = self.rows.len();
        }
        let dropped = received - self.rows.len();
        if dropped > 0 {
            self.truncated = true;
        }
        dropped
    }

    fn wire_bytes(&self) -> usize {
        serde_json::to_vec(self).map_or(0, |bytes| bytes.len())
    }

    pub(crate) fn summary(&self) -> String {
        let mut text = format!("{} rows from `{}`", self.returned, self.command);
        if !self.next_cursor.is_empty() {
            text.push_str(&format!("; next_cursor={}", self.next_cursor));
        }
        if self.truncated {
            text.push_str("; truncated");
        }
        text
    }
}

impl McpOutputSchema for PagedOutput {
    fn artifact_type() -> &'static str {
        "paged_table"
    }
    fn artifact_title(&self) -> Option<String> {
        Some(self.command.clone())
    }
}

fn without_raw_costs(mut row: BTreeMap<String, Value>) -> BTreeMap<String, Value> {
    let raw: Vec<String> = row
        .keys()
        .filter(|key| {
            key.strip_suffix(MICRODOLLARS_SUFFIX)
                .is_some_and(|prefix| row.contains_key(&format!("{prefix}_usd")))
        })
        .cloned()
        .collect();
    for key in raw {
        row.remove(&key);
    }
    row
}

pub(crate) fn page_limit(requested: u16, default: u16) -> u16 {
    if requested == 0 {
        default
    } else {
        requested.min(MAX_PAGE)
    }
}

pub(crate) fn flag_value(name: &str, value: &str) -> Result<String, ErrorData> {
    let value = value.trim();
    if value.is_empty() {
        return Ok(String::new());
    }
    if value.chars().any(|c| c.is_whitespace() || c.is_control()) || value.starts_with('-') {
        return Err(invalid(format!(
            "`{name}` must be a single value without spaces (got {value:?})"
        )));
    }
    Ok(shell_words::quote(value).into_owned())
}

pub(crate) async fn read_rows(
    location: &CliLocation,
    token: &str,
    command: &str,
) -> Result<Vec<Value>, ErrorData> {
    let value = read_value(location, token, command).await?;
    if value.get("lines").is_some() {
        return Ok(Vec::new());
    }
    Ok(with_dollar_siblings(normalize_cli(&value)?))
}

pub(crate) async fn read_value(
    location: &CliLocation,
    token: &str,
    command: &str,
) -> Result<Value, ErrorData> {
    let result = tokio::time::timeout(
        std::time::Duration::from_secs(60),
        cli::execute(location, command, token),
    )
    .await
    .map_err(|_error| failure(format!("`{command}` timed out")))??;
    if !result.success {
        return Err(failure(format!(
            "`{command}` failed with exit {}: {}",
            result.exit_code,
            result.stderr.trim()
        )));
    }
    serde_json::from_str(&result.stdout)
        .map_err(|_error| failure(format!("`{command}` returned malformed JSON")))
}

pub(crate) fn card_object(value: &Value) -> BTreeMap<String, Value> {
    value
        .get("sections")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|section| {
            let heading = section.get("heading")?.as_str()?;
            Some((heading.to_owned(), section.get("content")?.clone()))
        })
        .collect()
}
