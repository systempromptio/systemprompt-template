//! A routine proposal card's words in English.

use super::ProposalWords;

#[expect(
    clippy::match_same_arms,
    reason = "two keys can read the same in this language and still differ in another"
)]
#[expect(
    clippy::too_many_lines,
    reason = "one arm per key of the catalogue, read top to bottom"
)]
#[must_use]
pub(super) const fn text(key: ProposalWords) -> &'static str {
    match key {
        ProposalWords::CreateTitle => "The agent wants to create a task",
        ProposalWords::CreateNote => "Nothing is created until you press Schedule.",
        ProposalWords::UpdateTitle => "The agent wants to change a task",
        ProposalWords::UpdateNote => "Nothing changes until you press Save.",
        ProposalWords::DeleteTitle => "The agent wants to delete a task",
        ProposalWords::DeleteNote => {
            "Its schedule stops. Runs that already happened stay where they are."
        },
        ProposalWords::RunTitle => "Run now?",
        ProposalWords::RunNote => {
            "This task is set to Don't ask: it may edit files and run commands without asking you. Nothing runs until you press Run now."
        },
        ProposalWords::SettingsTitle => "The agent wants to change a setting",
        ProposalWords::Schedule => "Schedule",
        ProposalWords::Save => "Save",
        ProposalWords::Delete => "Delete",
        ProposalWords::RunNow => "Run now",
        ProposalWords::Edit => "Edit first",
        ProposalWords::DoneEditing => "Stop editing",
        ProposalWords::RejectReason => "Reject with a reason",
        ProposalWords::Reject => "Reject",
        ProposalWords::Cancel => "Cancel",
        ProposalWords::Reason => "Why not",
        ProposalWords::ReasonHint => "Tell the agent what to change",
        ProposalWords::Name => "Name",
        ProposalWords::Instructions => "Instructions",
        ProposalWords::NewInstructions => "New instructions",
        ProposalWords::Changes => "What changes",
        ProposalWords::Fields => "The task",
        ProposalWords::ChangeLine => "{{field}}: {{before}} to {{after}}",
        ProposalWords::FieldLine => "{{field}}: {{value}}",
        ProposalWords::None => "None",
        ProposalWords::On => "On",
        ProposalWords::Off => "Off",
        ProposalWords::FieldRoutine => "Task",
        ProposalWords::FieldSchedule => "Schedule",
        ProposalWords::FieldPlace => "Runs on",
        ProposalWords::FieldPermissions => "Permissions",
        ProposalWords::FieldFolder => "Project folder",
        ProposalWords::FieldConnectors => "Connectors",
        ProposalWords::FieldNotify => "Notifications",
        ProposalWords::FieldRuns => "Runs",
        ProposalWords::FieldCheck => "Only if",
        ProposalWords::FieldRetry => "If it fails",
        ProposalWords::FieldBackground => "Keep running tasks with the app closed",
        ProposalWords::FieldOrigin => "Origin",
        ProposalWords::WarnBypass => "The task may edit files and run commands without asking you.",
        ProposalWords::WarnCommand => {
            "Each run executes this command on your computer as you, without asking."
        },
        ProposalWords::WarnAsks => {
            "Each run waits for your answer when it needs permission for a tool."
        },
        ProposalWords::Missing => {
            "Not in your credentials yet: {{names}}. Create them there first; the agent never asks for their values in the chat."
        },
        ProposalWords::Credentials => "Credentials",
        ProposalWords::ShowInput => "Show full input",
        ProposalWords::HideInput => "Hide full input",
        ProposalWords::Failed => "Not done: {{cause}}",
        ProposalWords::Accepted => "Accepted",
        ProposalWords::Rejected => "Rejected",
        ProposalWords::RejectedWhy => "Rejected: {{reason}}",
        ProposalWords::CmdAccept => "Accept the proposal",
        ProposalWords::CmdEdit => "Edit the proposal first",
        ProposalWords::CmdCancelEdit => "Stop editing the proposal",
        ProposalWords::CmdOpenReject => "Reject the proposal with a reason",
        ProposalWords::CmdCancelReject => "Keep the proposal",
        ProposalWords::CmdReject => "Reject the proposal",
        ProposalWords::CmdToggleInput => "Show or hide the full input",
        ProposalWords::CmdCredentials => "Open the credentials",
        ProposalWords::CreateWithChat => "Create with chat",
        ProposalWords::CmdCreateWithChat => "Create a scheduled task in a chat",
        ProposalWords::SetupPrompt => {
            "Help me set up a scheduled task. Ask me what it should do, how often it should run, and when, then create it."
        },
        ProposalWords::FieldEvent => "Follows",
        ProposalWords::FieldCommand => "Command",
        ProposalWords::WithheldLine => {
            "{{field}}: {{value}}. Not carried out on this computer yet."
        },
        ProposalWords::CloudWaiting => {
            "Waiting for Cloud access. This card can be answered once Cloud is ready."
        },
        ProposalWords::CloudUnavailable => {
            "Cloud is not available to this account, so the task was not created there. The agent has been told."
        },
        ProposalWords::RetryValue => "{{attempts}} more tries, {{minutes}} minutes apart",
    }
}
