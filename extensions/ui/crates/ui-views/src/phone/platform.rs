//! What the phone's platform services hand the shell, and what the shell
//! asks of them. The camera's pairing-code scan, dictation and the push token
//! arrive as [`Platform`] inputs the destination that asked reads; a request
//! is a [`HostAction`] the host performs on the next frame. Documents and
//! photos are Rune's own pickers (`Tx::pick_file`), which the activity hands
//! to the system's.

use systemprompt_screens::governance::Fix;

use super::approvals::ApprovalsAsk;
use super::chat::ChatAsk;
use super::gate_intents::SignInAsk;
use super::inbox::InboxAsk;
use super::runs::RunsAsk;

/// Why dictation stopped without words.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DictationStop {
    NothingHeard,
    NotAvailable,
    NoPermission,
}

/// The platform recogniser's state: text only, no audio leaves the phone.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Dictation {
    Listening { heard: String },
    Heard { words: String },
    Stopped { reason: DictationStop },
}

/// Whether the phone may post notifications: allowed, not asked yet, or
/// refused by the person (the way back is the system's settings).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PushPermission {
    Granted,
    NotAsked,
    Denied,
}

/// The latest of each platform input. `pairing_code` is `Some(None)` when
/// the scan ended without a code; `push_token` is `Some(None)` when this
/// build has no push provider or the provider gave no token;
/// `push_permission` is `None` until the activity has reported it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Platform {
    pub pairing_code: Option<Option<String>>,
    pub dictation: Option<Dictation>,
    pub push_token: Option<Option<String>>,
    pub push_permission: Option<PushPermission>,
}

/// What the shell asks the host to do outside the view.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HostAction {
    /// Carry out the fix a failed sync offers.
    Fix(Fix),
    ScanPairingCode,
    StartDictation,
    StopDictation,
    RequestPushToken,
    /// Show the system's prompt to allow notifications.
    RequestPushPermission,
    /// Open the system's notification settings for this app.
    OpenNotificationSettings,
    /// Call the library's inbox for a press in the Inbox destination.
    Inbox(InboxAsk),
    /// Call the library's approvals for the Approvals destination.
    Approvals(ApprovalsAsk),
    SignIn(SignInAsk),
    /// Call the library's chat for the Chat destination.
    Chat(ChatAsk),
    /// Call the library's runs for the Runs and Schedules destinations.
    Runs(RunsAsk),
    /// Open the system's picker for a file to attach to the conversation.
    PickAttachment,
}
