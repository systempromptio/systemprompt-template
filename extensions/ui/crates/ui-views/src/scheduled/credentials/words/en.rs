//! The credentials pane's words in English.

use super::CredentialsWords;

#[expect(
    clippy::too_many_lines,
    reason = "one arm per key of the catalogue, read top to bottom"
)]
#[must_use]
pub(super) const fn text(key: CredentialsWords) -> &'static str {
    match key {
        CredentialsWords::Title => "Credentials",
        CredentialsWords::Description => {
            "The credentials your routines use to clone a repository or reach an MCP server. A secret is never shown again once it is saved."
        },
        CredentialsWords::Saved => "Your credentials · {{count}}",
        CredentialsWords::Empty => "No credentials saved yet.",
        CredentialsWords::Loading => "Reading your credentials.",
        CredentialsWords::Offline => {
            "You are offline. Your credentials show again when you are back."
        },
        CredentialsWords::Refused => "Not allowed: {{reason}}",
        CredentialsWords::Failed => "Your credentials could not be read: {{cause}}",
        CredentialsWords::Retry => "Try again",
        CredentialsWords::Managed => "Managed",
        CredentialsWords::ManagedHint => {
            "Managed for you with your sign-in. It cannot be revoked here."
        },
        CredentialsWords::Add => "Add a credential",
        CredentialsWords::Kind => "Kind of credential",
        CredentialsWords::TypeGit => "Git token",
        CredentialsWords::TypeGitHint => {
            "Clones a repository over HTTPS. A personal access token with read access (write if the routine pushes)."
        },
        CredentialsWords::TypeMcp => "MCP server token",
        CredentialsWords::TypeMcpHint => {
            "Lets a routine reach an MCP server that needs a key. One token, no spaces."
        },
        CredentialsWords::TypeUrl => "MCP server address",
        CredentialsWords::TypeUrlHint => {
            "The whole address of an MCP server whose key is inside the URL. One https URL, no spaces."
        },
        CredentialsWords::TypeGeneric => "Other secret",
        CredentialsWords::TypeGenericHint => {
            "Any other secret a routine needs, given to it as an environment variable. At least 6 characters."
        },
        CredentialsWords::Label => "Name",
        CredentialsWords::LabelHint => {
            "Letters, digits, dots, dashes and underscores; starts with a letter or digit; up to 63 characters. Routines use the credential by this name."
        },
        CredentialsWords::Secret => "Secret value",
        CredentialsWords::SecretHint => "It is never shown again.",
        CredentialsWords::Save => "Save credential",
        CredentialsWords::Saving => "Saving",
        CredentialsWords::Close => "Close",
        CredentialsWords::Revoke => "Revoke",
        CredentialsWords::RevokeTitle => "Revoke {{name}}?",
        CredentialsWords::RevokeText => {
            "Routines that use this credential fail until you save it again."
        },
        CredentialsWords::ReplaceTitle => "{{name}} already exists ({{type}}). Replace its value?",
        CredentialsWords::ReplaceText => {
            "Routines that use it get the new value from their next run."
        },
        CredentialsWords::Replace => "Replace",
        CredentialsWords::Keep => "Keep it",
        CredentialsWords::ExistsOther => {
            "{{name}} is already saved as {{type}}. Revoke it first, or choose another name."
        },
        CredentialsWords::Expired => "Expired: save it again",
        CredentialsWords::Missing => "Missing: save it again",
        CredentialsWords::Renew => "Save again",
        CredentialsWords::Grant => "Grant to a routine",
        CredentialsWords::GrantTitle => "Grant {{name}} to a routine",
        CredentialsWords::GrantNone => "No routine to grant it to.",
        CredentialsWords::UsedBy => "Used by {{names}}",
        CredentialsWords::Unused => "Not used by a routine",
        CredentialsWords::Fault => "Not saved: {{cause}}",
        CredentialsWords::NameEmpty => "Enter a name.",
        CredentialsWords::NameLong => "At most 63 characters.",
        CredentialsWords::NameStart => "Start with a letter or a digit.",
        CredentialsWords::NameChars => "Only letters, digits, dots, dashes and underscores.",
        CredentialsWords::ValueEmpty => "Enter the secret value.",
        CredentialsWords::ValueLong => "At most 4096 characters.",
        CredentialsWords::ValueSpaces => "An MCP token has no spaces.",
        CredentialsWords::ValueUrl => "An MCP address is one https URL, with no spaces.",
        CredentialsWords::ValueShort => "At least 6 characters.",
        CredentialsWords::CmdAdd => "Add a new credential",
        CredentialsWords::CmdCloseAdd => "Close the new credential",
        CredentialsWords::CmdGit => "Make it a Git token",
        CredentialsWords::CmdSave => "Save the credential",
        CredentialsWords::CmdReplace => "Replace the saved value",
        CredentialsWords::CmdRevoke => "Revoke the focused credential",
        CredentialsWords::CmdConfirmRevoke => "Confirm the revoke",
        CredentialsWords::CmdRenew => "Save the focused credential again",
        CredentialsWords::CmdGrant => "Grant the focused credential to a routine",
        CredentialsWords::CmdGrantTo => "Grant it to the focused routine",
        CredentialsWords::CmdDismiss => "Close the question",
        CredentialsWords::CmdRetry => "Read the credentials again",
    }
}
