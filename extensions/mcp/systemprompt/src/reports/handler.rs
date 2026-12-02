//! Authenticated report handlers dispatched through the existing MCP executor.

use super::{ReportInput, ReportOutput};
use crate::cli::CliLocation;
use crate::typed::CliCommand;
use rmcp::ErrorData;

#[derive(Debug, Clone, Copy)]
pub struct Report;

impl CliCommand for Report {
    type Input = ReportInput;
    type Output = ReportOutput;
    const NAME: &'static str = "admin_report";
    const DESCRIPTION: &'static str = "Read this platform's own AI usage and cost: spend, models, trends and sessions over a chosen window, with source coverage and an interactive dashboard. Reads the audit tables through the CLI; performs no administrative change. Jira and Confluence are NOT read here — use the atlassian server directly for those.";
    async fn run(
        input: ReportInput,
        cli: &CliLocation,
        token: &str,
    ) -> Result<(ReportOutput, String), ErrorData> {
        let output = super::platform::run(&input, cli, token).await?;
        let summary = format!(
            "{} — {}. {}",
            output.title,
            output.checked_at,
            if output.complete {
                "Sources loaded"
            } else {
                "Partial data; inspect source warnings"
            }
        );
        Ok((output, summary))
    }
}
