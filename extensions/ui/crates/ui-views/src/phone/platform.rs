//! What the phone's platform services hand the shell, and what the shell
//! asks of them. The camera's pairing-code scan, dictation and the push token
//! arrive as [`Platform`] inputs the destination that asked reads; a request
//! is a [`HostAction`] the host performs on the next frame. Documents and
//! photos are Rune's own pickers (`Tx::pick_file`), which the activity hands
//! to the system's.

use systemprompt_screens::governance::Fix;

use super::inbox::InboxAsk;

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

/// The latest of each platform input. `pairing_code` is `Some(None)` when
/// the scan ended without a code; `push_token` is `Some(None)` when this
/// build has no push provider or the provider gave no token.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Platform {
    pub pairing_code: Option<Option<String>>,
    pub dictation: Option<Dictation>,
    pub push_token: Option<Option<String>>,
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
    /// Call the library's inbox for a press in the Inbox destination.
    Inbox(InboxAsk),
}
