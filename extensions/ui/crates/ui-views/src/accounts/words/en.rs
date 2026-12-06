//! The instances views' words in English.

use super::AccountsWords;

#[expect(
    clippy::too_many_lines,
    reason = "one arm per key of the catalogue, read top to bottom"
)]
#[must_use]
pub(super) const fn text(key: AccountsWords) -> &'static str {
    match key {
        AccountsWords::ActionFailed => "That did not work. {{cause}}",
        AccountsWords::Active => "Active",
        AccountsWords::Add => "Add instance",
        AccountsWords::AddTitle | AccountsWords::CmdAdd => "Add an instance",
        AccountsWords::AddBody => {
            "Type the instance's address. It joins your list once you sign in; you choose when to make it active."
        },
        AccountsWords::Cancel => "Cancel",
        AccountsWords::Connect | AccountsWords::PillSignIn | AccountsWords::SignIn => "Sign in",
        AccountsWords::Description => {
            "Your skills, agents, servers and rules come from the active instance. Sign in to as many as you need; one is active at a time."
        },
        AccountsWords::Dismiss => "Dismiss",
        AccountsWords::Empty => "No instances yet. Add one to start.",
        AccountsWords::ExpiryTitle => "Your session ends soon",
        AccountsWords::ExpiryBody => {
            "Chats and the Drive can act as you until {{time}}. Renew now so they don't stop."
        },
        AccountsWords::LapseExpired => "Your sign-in expired",
        AccountsWords::LapseRevoked => "The instance no longer accepts this sign-in",
        AccountsWords::LapseRefused => "The instance refused the sign-in",
        AccountsWords::LapseSessionEnded => "Your session expired",
        AccountsWords::List | AccountsWords::PillMenu | AccountsWords::Title => "Instances",
        AccountsWords::MakeActive => "Make active",
        AccountsWords::Manage => "Manage instances",
        AccountsWords::NotNow => "Not now",
        AccountsWords::NoticeRegion => "Sign-in needed",
        AccountsWords::NoticeExpired => "Your sign-in to {{label}} has expired.",
        AccountsWords::NoticeRevoked => "{{label}} no longer accepts this computer's sign-in.",
        AccountsWords::NoticeRefused => "{{label}} refused your sign-in.",
        AccountsWords::NoticeSessionEnded => "Your session on {{label}} has expired.",
        AccountsWords::NoticeBody => {
            "Skills, agents, models and the Drive from {{label}} are paused until you sign in again in your browser."
        },
        AccountsWords::NoticeSessionBody => {
            "Chats and the Drive on {{label}} wait until you sign in again in your browser. Scheduled tasks keep running."
        },
        AccountsWords::Offline => "You're offline: what each instance shows may be out of date.",
        AccountsWords::OutcomeDenied => "The sign-in was declined in the browser.",
        AccountsWords::OutcomeTimedOut => "The browser sign-in timed out. Try again.",
        AccountsWords::OutcomeUnreachable => {
            "Can't reach the instance. Try again once you're online."
        },
        AccountsWords::OutcomeFailed => "The sign-in did not finish. Try again.",
        AccountsWords::PillChecking => "Connecting",
        AccountsWords::PillConnected => "Connected",
        AccountsWords::PillExpiring => "Session ends soon",
        AccountsWords::PillLabel => "Instance {{label}}: {{status}}",
        AccountsWords::PillNone => "No instance",
        AccountsWords::PillSignedOut | AccountsWords::StatusSignedOut => "Signed out",
        AccountsWords::PillTooOld => "Update needed",
        AccountsWords::PillUnreachable => "Unreachable",
        AccountsWords::ProbeChecking => "Checking the instance…",
        AccountsWords::ProbeConnecting | AccountsWords::Waiting => {
            "Finish signing in in your browser."
        },
        AccountsWords::ProbeFound => "Found {{host}}. Sign in to add it.",
        AccountsWords::ProbeRefused => "The instance refused this device.",
        AccountsWords::ProbeUnreachable => {
            "Can't reach this address. Check it and your connection."
        },
        AccountsWords::Recheck | AccountsWords::Retry => "Try again",
        AccountsWords::Remove => "Remove",
        AccountsWords::RemoveTitle => "Remove {{label}}?",
        AccountsWords::RemoveBody => {
            "This device forgets the instance and its sign-in. You can add it again later."
        },
        AccountsWords::Rename => "Rename",
        AccountsWords::RenameEmpty => "Give the instance a name.",
        AccountsWords::RenameField => "Instance name",
        AccountsWords::RenameTaken => "Another instance has that name.",
        AccountsWords::Renew => "Renew now",
        AccountsWords::RowMenu => "More for {{label}}",
        AccountsWords::MoveUp => "Move up",
        AccountsWords::MoveDown => "Move down",
        AccountsWords::RowMeta => "{{host}} · {{status}}",
        AccountsWords::Save => "Save",
        AccountsWords::SignInAgain => "Sign in again",
        AccountsWords::StatusChecking => "Checking…",
        AccountsWords::StatusPersonExpired => "Your session expired. Scheduled tasks keep running.",
        AccountsWords::StatusSignedIn => "Signed in",
        AccountsWords::StatusSignedInAs => "Signed in as {{user}}",
        AccountsWords::StatusTooOld => {
            "Version {{version}} is too old: this app needs {{needs}} or later"
        },
        AccountsWords::StatusUnreachable => "Can't reach the instance",
        AccountsWords::SwitchInstance => "Switch instance",
        AccountsWords::SwitchTo => "Switch to {{label}}",
        AccountsWords::Unavailable => "Instances are unavailable right now",
        AccountsWords::UrlField => "Instance address",
        AccountsWords::UrlHint => "For example https://acme.systemprompt.io",
        AccountsWords::UrlPlaceholder => "https://",
        AccountsWords::UrlInsecure => "Use https: plain http is only for this computer.",
        AccountsWords::UrlKnown => "This instance is already in your list.",
        AccountsWords::UrlMalformed => "That doesn't read as an address.",
        AccountsWords::Working => "Working…",
        AccountsWords::CmdCloseAdd => "Close adding an instance",
        AccountsWords::CmdCheckUrl => "Check the instance address",
        AccountsWords::CmdConnect => "Sign in to the new instance",
        AccountsWords::CmdActivate => "Make instance active",
        AccountsWords::CmdSignInAgain => "Sign in to instance again",
        AccountsWords::CmdCancelSignIn => "Cancel the browser sign-in",
        AccountsWords::CmdRecheck => "Check instance again",
        AccountsWords::CmdRename => "Rename instance",
        AccountsWords::CmdSaveRename => "Save instance name",
        AccountsWords::CmdCancelRename => "Cancel renaming",
        AccountsWords::CmdMoveUp => "Move instance up",
        AccountsWords::CmdMoveDown => "Move instance down",
        AccountsWords::CmdMenu => "Instance actions",
        AccountsWords::CmdCloseMenu => "Close instance actions",
        AccountsWords::CmdRemove => "Remove instance",
        AccountsWords::CmdConfirmRemove => "Confirm removing instance",
        AccountsWords::CmdCancelRemove => "Keep instance",
        AccountsWords::CmdRetry => "Reload instances",
        AccountsWords::CmdAsk => "Ask for access to instances",
        AccountsWords::CmdPill => "Show instance menu",
        AccountsWords::CmdClosePill => "Close instance menu",
        AccountsWords::CmdInstances => "Open instances",
        AccountsWords::CmdDismiss => "Dismiss sign-in notice",
        AccountsWords::CmdRenew => "Renew session",
        AccountsWords::CmdNotNow => "Remind me later about the session",
        AccountsWords::EmptyTitle => "No instances yet",
        AccountsWords::LineSynced => "{{status}} · {{synced}}",
        AccountsWords::SyncedJustNow => "Synced just now",
        AccountsWords::SyncedMinutes => "Synced {{count}} min ago",
        AccountsWords::SyncedHours => "Synced {{count}} h ago",
        AccountsWords::SyncedAt => "Synced {{time}}",
    }
}
