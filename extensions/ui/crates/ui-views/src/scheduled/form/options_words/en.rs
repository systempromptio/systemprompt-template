//! The routine form's option words in English.

use super::OptionWords;

#[expect(
    clippy::too_many_lines,
    reason = "one arm per key of the catalogue, read top to bottom"
)]
#[must_use]
pub(super) const fn text(key: OptionWords) -> &'static str {
    match key {
        OptionWords::Title => "Options",
        OptionWords::NotServed => "This app does not save these options yet.",
        OptionWords::Workspace => "Where it works",
        OptionWords::Folder => "Project folder",
        OptionWords::FolderNone => "No folder chosen.",
        OptionWords::FolderChoose => "Choose folder",
        OptionWords::FolderChange => "Change",
        OptionWords::FolderChoosing => "Choosing a folder.",
        OptionWords::FolderWithheld => "This app cannot choose a folder here.",
        OptionWords::Repository => "Repository",
        OptionWords::RepositoryPlaceholder => "https://github.com/team/repo",
        OptionWords::Branch => "Branch or tag",
        OptionWords::Size => "Size",
        OptionWords::SizeStandard => "Standard",
        OptionWords::SizeLarge => "Large",
        OptionWords::SizeLargeUnavailable => "Large is not available on your Cloud yet.",
        OptionWords::Permissions => "Permissions",
        OptionWords::PermAsk => "Ask me",
        OptionWords::PermBypass => "Do not ask",
        OptionWords::PermBypassWarning => {
            "The task may edit files and run commands without asking you."
        },
        OptionWords::Notify => "Notify me",
        OptionWords::NotifyEvery => "Every run",
        OptionWords::NotifyFailures => "Only when something fails",
        OptionWords::NotifyNever => "Never",
        OptionWords::Connectors => "Connectors",
        OptionWords::ConnectorsHelp => {
            "With an address, the secret is its token. Without one, the secret is the address."
        },
        OptionWords::ConnectorsEmpty => "No connectors.",
        OptionWords::ConnectorName => "Name",
        OptionWords::ConnectorUrl => "Address",
        OptionWords::ConnectorHeader => "Header",
        OptionWords::ConnectorSecret | OptionWords::VariableSecret => "Secret",
        OptionWords::AddConnector => "Add connector",
        OptionWords::Remove => "Remove",
        OptionWords::Variables => "Secrets as variables",
        OptionWords::VariablesHelp => {
            "The task gets each one as an environment variable; its value never shows in the log."
        },
        OptionWords::VariablesEmpty => "No variables.",
        OptionWords::VariableName => "Variable",
        OptionWords::AddVariable => "Add variable",
        OptionWords::NoSecrets => "You have no secrets yet. Add one in Credentials.",
        OptionWords::Retry => "Try a failed run again",
        OptionWords::RetryHint => "Up to five tries, some minutes apart.",
        OptionWords::RetryAttempts => "Tries",
        OptionWords::RetryMinutes => "Minutes apart",
        OptionWords::Check => "Check before each run",
        OptionWords::CheckWithheld => "Checks before a run are not run on this computer yet.",
        OptionWords::Event => "Run on an MCP event",
        OptionWords::EventServer => "MCP server",
        OptionWords::EventName => "Event",
        OptionWords::EventWithheld => "Running on an MCP event is not offered here yet.",
        OptionWords::FieldOn => "On",
        OptionWords::ErrFolder => "Choose the folder the task works in.",
        OptionWords::ErrRepository => "The repository must start with https://.",
        OptionWords::ErrConnectorName => "Each connector needs a name.",
        OptionWords::ErrConnectorSecret => "Each connector needs a secret.",
        OptionWords::ErrConnectorUrl => "A connector's address must start with https://.",
        OptionWords::ErrConnectorsRepeated => "{{names}}: more than one connector has this name.",
        OptionWords::ErrTooMany => "At most {{max}}.",
        OptionWords::ErrVariableName => {
            "Variables use capital letters, digits and _, and do not start with a digit."
        },
        OptionWords::ErrVariableSecret => "Each variable needs a secret.",
        OptionWords::ErrVariablesRepeated => "{{names}}: more than one variable has this name.",
        OptionWords::ErrSize => "Large is not available on your Cloud yet: choose Standard.",
        OptionWords::ErrRetryAttempts => "A failed run is tried again 1 to 5 times.",
        OptionWords::ErrRetryMinutes => "Tries are 1 to 1440 minutes apart.",
        OptionWords::ErrFieldRequired => "This field is required.",
        OptionWords::ErrFieldChoice => "Choose one of the listed values.",
        OptionWords::ErrFieldUnavailable => "Not available: {{reason}}",
    }
}
