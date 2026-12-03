//! The remote pages' words in English.

use super::PhoneRemoteWords;

#[expect(
    clippy::too_many_lines,
    reason = "one arm per key of the catalogue, read top to bottom"
)]
#[must_use]
pub(super) const fn text(key: PhoneRemoteWords) -> &'static str {
    match key {
        PhoneRemoteWords::Title => "Remote control",
        PhoneRemoteWords::PairTitle => "Pair a desktop",
        PhoneRemoteWords::PairLead => {
            "On the desktop, open Remote control and choose Pair a phone. Scan the code it shows, or paste it here."
        },
        PhoneRemoteWords::Scan => "Scan the code",
        PhoneRemoteWords::CodeLabel => "Pairing code",
        PhoneRemoteWords::CodePlaceholder => "Paste the code from the desktop",
        PhoneRemoteWords::ReadCode => "Use this code",
        PhoneRemoteWords::Reading => "Reading the code",
        PhoneRemoteWords::ConfirmTitle => "Is this your desktop?",
        PhoneRemoteWords::ConfirmLead => {
            "Check that the desktop shows the same key before you pair. The code works once and stops working at {{time}}."
        },
        PhoneRemoteWords::Instance => "Instance: {{instance}}",
        PhoneRemoteWords::Fingerprint => "Desktop key: {{fingerprint}}",
        PhoneRemoteWords::NameLabel => "Name this phone",
        PhoneRemoteWords::NamePlaceholder => "My phone",
        PhoneRemoteWords::Pair => "Pair",
        PhoneRemoteWords::Cancel => "Cancel",
        PhoneRemoteWords::Pairing => "Pairing",
        PhoneRemoteWords::FailedTitle => "Could not pair",
        PhoneRemoteWords::Expired => "This code has expired. Make a new one on the desktop.",
        PhoneRemoteWords::AlreadyUsed => {
            "This code was already used. Make a new one on the desktop."
        },
        PhoneRemoteWords::WrongInstance => {
            "This code is for {{found}}, but this phone is signed in to {{expected}}."
        },
        PhoneRemoteWords::RelayUnreachable => {
            "Cannot reach the relay of the instance. Check the connection and try again."
        },
        PhoneRemoteWords::Unreadable => "This is not a pairing code.",
        PhoneRemoteWords::CameraDenied => {
            "The camera is not allowed. Type the code instead, or allow the camera in the phone settings."
        },
        PhoneRemoteWords::TryAgain => "Try again",
        PhoneRemoteWords::Desktops => "Paired desktops",
        PhoneRemoteWords::NoDesktops => "No desktop is paired with this phone yet.",
        PhoneRemoteWords::Online => "Connected",
        PhoneRemoteWords::NotOnline => "Not connected",
        PhoneRemoteWords::LastSeen => "Last seen {{time}}",
        PhoneRemoteWords::Rename => "Rename",
        PhoneRemoteWords::RenameLabel => "Desktop name",
        PhoneRemoteWords::Save => "Save",
        PhoneRemoteWords::Unpair => "Unpair",
        PhoneRemoteWords::UnpairTitle => "Unpair {{name}}?",
        PhoneRemoteWords::UnpairLead => {
            "The desktop is disconnected at once and this phone has to be paired again to reach it."
        },
        PhoneRemoteWords::Keep => "Keep",
        PhoneRemoteWords::Loading => "Loading",
        PhoneRemoteWords::Offline => "This phone is offline.",
        PhoneRemoteWords::Refused => "The instance refused remote control.",
        PhoneRemoteWords::LoadFailed => "Could not load: {{why}}",
        PhoneRemoteWords::Retry => "Retry",
        PhoneRemoteWords::Back => "Back",
        PhoneRemoteWords::Sessions => "Sessions",
        PhoneRemoteWords::NoSessions => "No sessions on this desktop yet.",
        PhoneRemoteWords::Connecting => "Connecting to {{name}}",
        PhoneRemoteWords::Reconnecting => "Reconnecting to {{name}}, attempt {{attempt}}",
        PhoneRemoteWords::LinkOffline => {
            "{{name}} is not connected. What you see may be out of date."
        },
        PhoneRemoteWords::Gone => {
            "{{name}} went away. It may be asleep or have turned Remote control off."
        },
        PhoneRemoteWords::Working => "Working",
        PhoneRemoteWords::NeedsYou => "Needs you",
        PhoneRemoteWords::Done => "Done",
        PhoneRemoteWords::Error => "Error",
        PhoneRemoteWords::Background => "{{count}} in the background",
        PhoneRemoteWords::Updated => "{{project}}, {{time}}",
        PhoneRemoteWords::You => "You: {{text}}",
        PhoneRemoteWords::Thinking => "Thinking",
        PhoneRemoteWords::Thought => "Thought for {{seconds}} s",
        PhoneRemoteWords::ThoughtPlain => "Thought",
        PhoneRemoteWords::Tools => "{{count}} tool calls",
        PhoneRemoteWords::ToolsRunning => "{{count}} tool calls, {{running}} running",
        PhoneRemoteWords::ToolsFailed => "{{count}} tool calls, {{failed}} failed",
        PhoneRemoteWords::ToolLine => "{{name}}: {{label}}, {{status}}",
        PhoneRemoteWords::ToolRunning => "running",
        PhoneRemoteWords::ToolDone => "done",
        PhoneRemoteWords::ToolError => "failed",
        PhoneRemoteWords::Question => "The agent asks",
        PhoneRemoteWords::ReplyLabel => "Your reply",
        PhoneRemoteWords::ReplyPlaceholder => "Type an answer",
        PhoneRemoteWords::Answer => "Answer",
        PhoneRemoteWords::Dismiss => "Dismiss",
        PhoneRemoteWords::Answered => "Answered",
        PhoneRemoteWords::Permission => "Permission needed: {{action}}",
        PhoneRemoteWords::Approve => "Approve",
        PhoneRemoteWords::Deny => "Deny",
        PhoneRemoteWords::Interrupted => "Stopped",
        PhoneRemoteWords::TurnFailed => "This turn failed",
        PhoneRemoteWords::Composer => "Message the desktop",
        PhoneRemoteWords::ComposerPlaceholder => "Ask the agent on the desktop",
        PhoneRemoteWords::Stop => "Stop",
        PhoneRemoteWords::Opening => "Opening the session",
        PhoneRemoteWords::Empty => "Nothing in this session yet.",
        PhoneRemoteWords::RenameUnoffered => {
            "The desktop keeps the name it chose. Renaming it from the phone is not offered yet."
        },
        PhoneRemoteWords::Revoked => "{{name}} unpaired this phone. Pair again from a new code.",
        PhoneRemoteWords::KeyChanged => {
            "{{name}} answered with another key. Pair again from a new code to trust it."
        },
        PhoneRemoteWords::NotPaired => "No desktop is paired, so the phone could not send that.",
        PhoneRemoteWords::DesktopRefused => {
            "The desktop refused that. The session may have moved on."
        },
        PhoneRemoteWords::LinkFailed => "The link to the desktop failed before it answered.",
        PhoneRemoteWords::PairAgain => "Pair again",
        PhoneRemoteWords::Unknown => "Something the phone cannot show: {{label}}",
    }
}
