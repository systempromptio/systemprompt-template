//! The desktop remote control page as `DynWork` draws it.
//!
//! It holds the switch and what turning it on means, the relay's state, the
//! pairing panel with its QR, typed code, countdown and steps, the paired
//! phones with rename and revoke, the security notes, and the live line
//! while a phone drives a session.
//!
//! The host maps core's remote state onto these models; a press hands it an
//! intent and changes nothing here.

mod bindings;
mod devices;
mod live;
mod log;
mod page;
mod pairing;
mod security;
mod words;

pub use bindings::remote_bindings_in;
pub use live::{REMOTE_INDICATOR_KEY, REMOTE_LIVE_KEY, remote_live};
pub use log::{
    LOG_LENGTH, LogEntry, LogEvent, LogLine, REMOTE_LOG_KEY, connections, indicator,
    indicator_text, line_text, shown_lines, span, stamp,
};
pub use page::{REMOTE_PAGE_KEY, remote_page};

use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_components::theme::rune::TextEdit;

use crate::transcript::RowRef;

/// Whether the page has the remote state to draw.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum RemoteLoad {
    #[default]
    Loading,
    Ready,
    Offline,
    Failed {
        reason: String,
    },
}

/// Why the active instance offers no remote control.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RemoteNotOffered {
    NoRelay,
    Policy,
    SignedOut,
}

/// Where the outbound connection to the instance's relay stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum RelayState {
    #[default]
    Off,
    Idle,
    Connecting,
    Connected,
    Unreachable,
    Refused,
    Insecure,
    NotOffered(RemoteNotOffered),
}

/// A pairing code on show: what the QR holds, the code to type, and the
/// seconds before it stops working.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ShownPairingCode {
    pub payload: String,
    pub code: String,
    pub seconds_left: u32,
    pub copied: bool,
}

/// Where the pairing panel stands.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum PairingPanel {
    #[default]
    Closed,
    Creating,
    Shown(ShownPairingCode),
    Expired,
    Refused,
    Failed {
        reason: String,
    },
}

/// The kind of phone a pairing came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum RemotePlatform {
    Ios,
    Android,
    #[default]
    Other,
}

/// A paired phone; `last_seen` and `paired` come formatted in the app's
/// language by the host.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct PairedPhone {
    pub id: RowRef,
    pub name: String,
    pub platform: RemotePlatform,
    pub online: bool,
    pub last_seen: Option<String>,
    pub paired: String,
}

/// The revoke the page is asking about.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RevokeAsk {
    One(RowRef),
    All,
}

/// A session a phone is driving now.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct LiveShare {
    pub session: RowRef,
    pub title: String,
    pub phone: String,
}

/// What the remote control page draws.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RemotePageModel {
    pub locale: Locale,
    pub load: RemoteLoad,
    pub enabled: bool,
    pub busy: bool,
    pub asking: bool,
    pub instance: String,
    pub relay: RelayState,
    pub fingerprint: Option<String>,
    pub key_changed: Option<String>,
    pub pairing: PairingPanel,
    pub phones: Vec<PairedPhone>,
    pub renaming: Option<RowRef>,
    pub rename_empty: bool,
    pub revoking: Option<RevokeAsk>,
    pub live: Vec<LiveShare>,
    pub log: Vec<LogEntry>,
    pub log_open: bool,
}

impl RemotePageModel {
    // Why: pairing needs the relay up, as `DynWork` disables Pair otherwise.
    #[must_use]
    pub const fn can_pair(&self) -> bool {
        self.enabled && matches!(self.relay, RelayState::Connected)
    }
}

/// A press on the remote control page, for the host to act on.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum RemoteIntent {
    Toggle,
    ConfirmEnable,
    CancelEnable,
    Retry,
    Pair,
    RefreshPairing,
    ClosePairing,
    CopyCode,
    Rename(RowRef),
    SaveRename,
    CancelRename,
    Revoke(RowRef),
    RevokeAll,
    ConfirmRevoke,
    CancelRevoke,
    AcknowledgeKey,
    OpenShared(RowRef),
    StopSharing(RowRef),
    ShowMoreLog,
}

impl RemoteIntent {
    #[must_use]
    pub const fn rename(row: RowRef) -> Self {
        Self::Rename(row)
    }

    #[must_use]
    pub const fn revoke(row: RowRef) -> Self {
        Self::Revoke(row)
    }

    #[must_use]
    pub const fn open_shared(row: RowRef) -> Self {
        Self::OpenShared(row)
    }

    #[must_use]
    pub const fn stop_sharing(row: RowRef) -> Self {
        Self::StopSharing(row)
    }
}

/// The host's handler and the rename field it lends the page.
#[derive(Debug)]
pub struct RemoteHost<'a, S> {
    pub send: fn(&mut S, RemoteIntent),
    pub name: &'a TextEdit,
    pub edit: for<'b> fn(&'b mut S) -> &'b mut TextEdit,
}

impl<S> Clone for RemoteHost<'_, S> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<S> Copy for RemoteHost<'_, S> {}

// Why: a countdown as minutes and seconds, the way a clock reads it.
pub(crate) fn clock(seconds: u32) -> String {
    format!("{}:{:02}", seconds / 60, seconds % 60)
}
