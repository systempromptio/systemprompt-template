//! AI cost per user over a window, paged from the CLI's cost breakdown.

use super::{CliCommand, PagedOutput, UsageByUserInput, flag_value, page_limit, read_rows};
use crate::cli::CliLocation;
use rmcp::ErrorData;

#[derive(Debug, Clone, Copy)]
pub struct UsageByUser;

pub fn command(input: &UsageByUserInput) -> Result<String, ErrorData> {
    let mut command = format!(
        "analytics costs breakdown --by user --since {} --limit {}",
        flag_value("since", &input.since)?,
        page_limit(input.limit, 50)
    );
    let until = flag_value("until", &input.until)?;
    if !until.is_empty() {
        command.push_str(&format!(" --until {until}"));
    }
    Ok(command)
}

impl CliCommand for UsageByUser {
    type Input = UsageByUserInput;
    type Output = PagedOutput;
    const NAME: &'static str = "usage_by_user";
    const DESCRIPTION: &'static str = "Rank this platform's users by AI spend over a window: cost, request count, tokens and distinct conversations per user, highest spend first. The `name` column is `<user_id> (<display name>)`; pass the id to `request_log` to see that user's requests. Costs are in `cost_usd`. Emails are not available here — use `users` for the roster. Spend only: for what people did, active days and skills use `user_activity`. It excludes deleted users, so its totals can be below a sum of `request_log` rows; report both figures rather than explaining the gap.";
    async fn run(
        input: UsageByUserInput,
        cli: &CliLocation,
        token: &str,
    ) -> Result<(PagedOutput, String), ErrorData> {
        let command = command(&input)?;
        let rows = read_rows(cli, token, &command).await?;
        let limit = usize::from(page_limit(input.limit, 50));
        let mut output = PagedOutput::new(command, rows);
        let full = output.returned >= limit;
        output.fit_to_budget(super::MAX_OUTPUT_BYTES);
        output.truncated |= full;
        output.hint = if output.truncated {
            "The page is full; raise `limit` (max 100) or narrow `since`/`until` to see every user."
                .to_owned()
        } else {
            "Every user with spend in the window is listed.".to_owned()
        };
        let summary = output.summary();
        Ok((output, summary))
    }
}
