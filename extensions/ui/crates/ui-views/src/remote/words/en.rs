//! The remote control page's words in English.

use super::RemoteWords;

#[expect(
    clippy::too_many_lines,
    reason = "one arm per key of the catalogue, read top to bottom"
)]
#[must_use]
pub(super) const fn text(key: RemoteWords) -> &'static str {
    match key {
        RemoteWords::Title => "Remote control",
        RemoteWords::Description => {
            "Use the app from your phone. The phone talks to this computer through your instance, end-to-end encrypted: the instance only passes on what it cannot read."
        },
        RemoteWords::Loading => "Loading remote control",
        RemoteWords::Unavailable => "Remote control is unavailable right now: {{reason}}",
        RemoteWords::Offline => "You are offline: remote control comes back when you reconnect.",
        RemoteWords::ToggleTitle => "Allow paired phones to connect",
        RemoteWords::ToggleOff => {
            "Off by default. While it is on, the app keeps an outbound connection to the active instance."
        },
        RemoteWords::ToggleOn => {
            "On. A paired phone can reach this computer while the app is open."
        },
        RemoteWords::ConfirmTitle => "Turn on remote control?",
        RemoteWords::ConfirmText => {
            "A phone you pair can read and write your sessions, send prompts, change the agent and model, and answer permission requests and questions, as if it were this computer. It cannot open terminals, run shell commands or write files directly. You can revoke a phone at any time."
        },
        RemoteWords::ConfirmOn => "Turn on",
        RemoteWords::Cancel => "Cancel",
        RemoteWords::RelayTitle => "Connection",
        RemoteWords::RelayOff => "Off",
        RemoteWords::RelayIdle => "Waiting for a signed-in active instance",
        RemoteWords::RelayConnecting => "Connecting to {{instance}}…",
        RemoteWords::RelayConnected => "Connected through {{instance}}",
        RemoteWords::RelayUnreachable => "Can't reach the relay of {{instance}}; retrying",
        RemoteWords::RelayRefused => "{{instance}} refused remote control; retrying",
        RemoteWords::RelayInsecure => "This device's secure storage is locked",
        RemoteWords::RelayNotOffered => "{{instance}} does not offer remote control.",
        RemoteWords::ReasonNoRelay => "This instance runs no relay.",
        RemoteWords::ReasonPolicy => "Your organisation has turned it off.",
        RemoteWords::ReasonSignedOut => "Sign in to the instance to use it.",
        RemoteWords::Retry => "Try again",
        RemoteWords::Pair => "Pair a phone",
        RemoteWords::PairText => {
            "Scan this code with the app on your phone, signed in to {{instance}}, or type the code under Enter the code manually. It works once."
        },
        RemoteWords::PairQr => "Pairing code",
        RemoteWords::PairCode => "Code to type: {{code}}",
        RemoteWords::PairCodeTitle => "Code to type",
        RemoteWords::PairExpires => "Stops working in {{time}}",
        RemoteWords::PairExpired => "This code has expired. Make a new one.",
        RemoteWords::PairRefresh => "New code",
        RemoteWords::PairCreating => "Creating a pairing code",
        RemoteWords::PairFailed => "The app could not create a pairing code: {{reason}}",
        RemoteWords::PairRefused => "{{instance}} does not let you pair phones.",
        RemoteWords::PairClose => "Done",
        RemoteWords::PairCopy => "Copy code",
        RemoteWords::PairCopied => "Copied",
        RemoteWords::PairSteps => "On your phone",
        RemoteWords::PairStepOpen => "1. Open the app and sign in to {{instance}}.",
        RemoteWords::PairStepScan => "2. Choose Pair with a computer and scan the code.",
        RemoteWords::PairStepCompare => "3. Check that the phone shows this computer's key below.",
        RemoteWords::DevicesTitle => "Paired phones",
        RemoteWords::DevicesEmpty => "No phone is paired with this computer yet.",
        RemoteWords::Online => "Connected",
        RemoteWords::OfflineDevice => "Not connected",
        RemoteWords::LastSeen => "Last seen {{time}}",
        RemoteWords::NeverSeen => "Not seen since pairing",
        RemoteWords::Paired => "Paired {{time}}",
        RemoteWords::Ios => "iPhone",
        RemoteWords::Android => "Android",
        RemoteWords::OtherPlatform => "Phone",
        RemoteWords::Rename => "Rename",
        RemoteWords::RenameField => "Name of {{name}}",
        RemoteWords::RenameSave => "Save",
        RemoteWords::RenameEmpty => "Give the phone a name.",
        RemoteWords::Revoke => "Revoke",
        RemoteWords::RevokeTitle => "Revoke {{name}}?",
        RemoteWords::RevokeText => {
            "The phone is disconnected at once and has to be paired again to connect."
        },
        RemoteWords::RevokeAll => "Revoke all",
        RemoteWords::RevokeAllTitle => "Revoke every phone?",
        RemoteWords::RevokeAllText => {
            "All {{count}} phones are disconnected at once and have to be paired again to connect."
        },
        RemoteWords::SecurityTitle => "Security",
        RemoteWords::Fingerprint => "This computer's key: {{fingerprint}}",
        RemoteWords::FingerprintHint => {
            "When you pair, the phone shows the same key. If it differs, stop and do not pair."
        },
        RemoteWords::CanDo => {
            "A phone can read and write your sessions, send prompts, change the agent and model, and answer permission requests and questions."
        },
        RemoteWords::CannotDo => {
            "It cannot open terminals, run shell commands or write files directly."
        },
        RemoteWords::KeyChangedTitle => "The key of {{name}} changed",
        RemoteWords::KeyChangedText => {
            "The phone no longer proves it is the one you paired, so it cannot connect. Revoke it and pair it again if you reset it yourself."
        },
        RemoteWords::KeyChangedAck => "I understand",
        RemoteWords::LiveTitle => "A phone is driving a session",
        RemoteWords::LiveOne => "{{name}} is driving {{session}}",
        RemoteWords::LiveOpen => "Open session",
        RemoteWords::StopSharing => "Stop sharing",
        RemoteWords::CmdToggle => "Turn remote control on or off",
        RemoteWords::CmdConfirm => "Confirm turning on remote control",
        RemoteWords::CmdCancel => "Cancel the remote control question",
        RemoteWords::CmdRetry => "Reconnect remote control",
        RemoteWords::CmdRefresh => "Make a new pairing code",
        RemoteWords::CmdClosePairing => "Close the pairing code",
        RemoteWords::CmdCopy => "Copy the pairing code",
        RemoteWords::CmdRename => "Rename the phone",
        RemoteWords::CmdSaveRename => "Save the phone's name",
        RemoteWords::CmdCancelRename => "Cancel renaming",
        RemoteWords::CmdRevoke => "Revoke the phone",
        RemoteWords::CmdRevokeAll => "Revoke every phone",
        RemoteWords::CmdConfirmRevoke => "Confirm revoking",
        RemoteWords::CmdCancelRevoke => "Keep the phone",
        RemoteWords::CmdAcknowledge => "Dismiss the key warning",
        RemoteWords::CmdOpenShared => "Open the shared session",
        RemoteWords::CmdStopSharing => "Stop sharing the session",
        RemoteWords::PairTextUnnamed => {
            "Scan this code with the app on your phone, signed in to your instance, or type the code under Enter the code manually. It works once."
        },
        RemoteWords::PairStepOpenUnnamed => "1. Open the app and sign in to your instance.",
        RemoteWords::RelayConnectingUnnamed => "Connecting to your instance…",
        RemoteWords::RelayConnectedUnnamed => "Connected through your instance",
        RemoteWords::RelayNotOfferedUnnamed => "This instance does not offer remote control.",
        RemoteWords::PairRefusedUnnamed => "This instance does not let you pair phones.",
        RemoteWords::RelayUnreachableUnnamed => "Can't reach the relay of your instance; retrying",
        RemoteWords::RelayRefusedUnnamed => "Your instance refused remote control; retrying",
        RemoteWords::UnavailableTitle => "Remote control is unavailable right now",
        RemoteWords::PairNeedsRelay => {
            "Pairing opens once remote control is connected to your instance."
        },
        RemoteWords::DevicesEmptyTitle => "No paired phones",
        RemoteWords::LogTitle => "Connection log",
        RemoteWords::LogEmptyTitle => "No connections yet",
        RemoteWords::LogEmpty => {
            "Each time a paired phone connects, disconnects or is refused, it is noted here."
        },
        RemoteWords::LogMore => "Show more",
        RemoteWords::CmdShowMoreLog => "Show the whole connection log",
        RemoteWords::LogPaired => "{{name}} paired",
        RemoteWords::LogConnected => "{{name}} connected",
        RemoteWords::LogDisconnected => "{{name}} disconnected",
        RemoteWords::LogRevoked => "{{name}} revoked",
        RemoteWords::LogRefused => "{{name}} refused",
        RemoteWords::LogOnce => "{{line}}, {{at}}",
        RemoteWords::LogTimes => "{{line}} {{count}} times, {{from}} – {{to}}",
        RemoteWords::LogStamp => "{{date}}, {{time}}",
        RemoteWords::LogAm => "AM",
        RemoteWords::LogPm => "PM",
        RemoteWords::IndicatorOne => "{{name}} is connected",
        RemoteWords::IndicatorMany => "{{count}} phones are connected",
    }
}
