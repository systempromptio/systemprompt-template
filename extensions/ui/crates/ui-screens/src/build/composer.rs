//! The composer's submission: a prompt or a slash command, the delivery it
//! asks for, and where it goes once submitted.
//!
//! Copyright (c) systemprompt.io — Business Source License 1.1.
//! See <https://systemprompt.io> for licensing details.

use systemprompt_models::session::run::{CommandInfo, Delivery};
pub use systemprompt_screens::composer::Submission;

/// A known slash command and its arguments.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommandCall {
    pub name: String,
    pub arguments: String,
    pub delivery: Delivery,
}

/// What a submission to an open session is.
#[derive(Debug, Clone, PartialEq)]
pub enum Intent {
    Prompt(Submission),
    Command(CommandCall),
}

#[must_use]
pub fn classify(submission: Submission, commands: &[CommandInfo]) -> Intent {
    match slash_command(&submission.text, commands) {
        Some((name, arguments))
            if submission.attachments.is_empty() && submission.form.is_none() =>
        {
            Intent::Command(CommandCall {
                name,
                arguments,
                delivery: submission.delivery,
            })
        },
        _ => Intent::Prompt(submission),
    }
}

#[must_use]
pub fn slash_command(text: &str, commands: &[CommandInfo]) -> Option<(String, String)> {
    let rest = text.trim_start().strip_prefix('/')?;
    let (name, arguments) = match rest.split_once(char::is_whitespace) {
        Some((name, arguments)) => (name, arguments.trim()),
        None => (rest.trim_end(), ""),
    };
    commands
        .iter()
        .any(|command| command.name == name)
        .then(|| (name.to_owned(), arguments.to_owned()))
}

/// Where the composer's submission goes.
#[derive(Debug, Clone, PartialEq)]
pub enum SubmitRoute {
    Nothing,
    Session(Intent),
    NewSession(Submission),
}

#[must_use]
pub fn submit_route(
    submission: Submission,
    has_session: bool,
    commands: &[CommandInfo],
) -> SubmitRoute {
    if submission.is_empty() {
        SubmitRoute::Nothing
    } else if has_session {
        SubmitRoute::Session(classify(submission, commands))
    } else {
        SubmitRoute::NewSession(submission)
    }
}
