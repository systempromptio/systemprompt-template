//! The AI request log over a window, filtered and paged by cursor.

use super::{CliCommand, PagedOutput, RequestLogInput, flag_value, page_limit, read_rows};
use crate::cli::CliLocation;
use rmcp::ErrorData;
// JSON: rows are the CLI's own row objects.
use serde_json::Value;
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy)]
pub struct RequestLog;

pub fn command(input: &RequestLogInput) -> Result<String, ErrorData> {
    let mut command = format!(
        "infra logs request list --since {} --limit {}",
        flag_value("since", &input.since)?,
        page_limit(input.limit, 50)
    );
    for (flag, value) in [
        ("until", &input.until),
        ("user", &input.user),
        ("model", &input.model),
        ("provider", &input.provider),
        ("before", &input.cursor),
    ] {
        let value = flag_value(flag, value)?;
        if !value.is_empty() {
            command.push_str(&format!(" --{flag} {value}"));
        }
    }
    Ok(command)
}

pub(crate) fn next_cursor(rows: &[BTreeMap<String, Value>], page_full: bool) -> String {
    if !page_full {
        return String::new();
    }
    rows.last()
        .and_then(|row| row.get("cursor"))
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned()
}

impl CliCommand for RequestLog {
    type Input = RequestLogInput;
    type Output = PagedOutput;
    const NAME: &'static str = "request_log";
    const DESCRIPTION: &'static str = "List AI gateway requests newest first, at most 100 per page and cut shorter when the rows would be too large to read: request_id, timestamp, user_id, model, tokens (`input+cachedc/output(reasoningr)`), cost, latency and status. Filter by `user`, `model`, `provider` and a `since`/`until` window; page backwards by passing the returned `next_cursor` as `cursor`. Pass a row's `request_id` to `conversation_audit` to read what was said.";
    async fn run(
        input: RequestLogInput,
        cli: &CliLocation,
        token: &str,
    ) -> Result<(PagedOutput, String), ErrorData> {
        let command = command(&input)?;
        let rows = read_rows(cli, token, &command).await?;
        let page_full = rows.len() >= usize::from(page_limit(input.limit, 50));
        let mut output = PagedOutput::new(command, rows);
        let dropped = output.fit_to_budget(super::MAX_OUTPUT_BYTES);
        let cursor = next_cursor(&output.rows, page_full || dropped > 0);
        output.truncated |= input.limit > super::MAX_PAGE;
        output.hint = if cursor.is_empty() {
            "Last page for these filters.".to_owned()
        } else {
            "Older rows exist: call again with `cursor` set to `next_cursor`.".to_owned()
        };
        output.next_cursor = cursor;
        let summary = output.summary();
        Ok((output, summary))
    }
}
