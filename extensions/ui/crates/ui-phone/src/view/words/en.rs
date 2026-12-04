//! The shell's words in English.

use super::ShellWords;

#[must_use]
pub(super) const fn text(key: ShellWords) -> &'static str {
    match key {
        ShellWords::NewChat => "New chat",
        ShellWords::ChatNotOffered => "Chat is not offered on this instance.",
        ShellWords::NoAgent => "No agent is available to talk to yet.",
        ShellWords::Listening => "Listening",
        ShellWords::Search => "Search",
        ShellWords::SearchSessions => "Search sessions",
        ShellWords::Sessions => "Sessions",
        ShellWords::Recent => "Recent",
        ShellWords::Sections => "Sections",
        ShellWords::Settings => "Settings",
        ShellWords::SignedIn => "Signed in",
        ShellWords::Synced => "Synced",
        ShellWords::Reconnecting => "Reconnecting",
        ShellWords::Offline => "Offline",
        ShellWords::NotSynced => "Not synced",
        ShellWords::Hello => "Hello",
        ShellWords::Starting => "Starting",
        ShellWords::NeedsYou => "Needs you",
        ShellWords::Waiting => "{{count}} waiting",
        ShellWords::Notices => "Notices",
        ShellWords::Inbox => "Inbox",
        ShellWords::Notification => "Notification",
        ShellWords::Request => "Request",
        ShellWords::Approvals => "Approvals",
        ShellWords::Runs => "Runs",
        ShellWords::Schedules => "Schedules",
        ShellWords::Governance => "Governance",
        ShellWords::Documents => "Documents",
        ShellWords::Remote => "Remote",
        ShellWords::SignIn => "Sign in",
        ShellWords::Home => "Home",
        ShellWords::StartRun => "Start a run",
        ShellWords::Run => "Run",
        ShellWords::Back => "Back",
        ShellWords::OpenNavigation => "Open navigation",
        ShellWords::LabelWaiting => "{{label}}, {{count}} waiting",
    }
}
