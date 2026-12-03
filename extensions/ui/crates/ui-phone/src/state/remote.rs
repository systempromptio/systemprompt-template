//! The phone's remote control of a paired desktop: pairing, the paired
//! desktops, and one desktop's sessions driven from the phone.
//!
//! A press changes what is local at once (the step, a confirm, a draft) and
//! queues a [`PhoneRemoteIntent`] in the outbox; the join hands queued intents
//! to core's `RemoteControl` and maps its snapshots back onto this state.

use chrono::{DateTime, Utc};
use systemprompt_identifiers::DeviceId;
use systemprompt_identifiers::engine::{PermissionId, QuestionId, SessionId};
use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_components::theme::rune::TextEdit;

pub use crate::view::remote::model::{
    RemoteActionFault, RemoteBlock, RemoteDesktopRow, RemoteOption, RemotePairedDesktop,
    RemotePermission, RemoteQuestion, RemoteQuestionItem, RemoteSession, RemoteSessionRow,
    RemoteStatus, RemoteTool, RemoteToolStatus, RemoteTurn, RemoteTurnStatus,
};

/// What the remote pages are showing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum RemoteScreen {
    Pair,
    #[default]
    Desktops,
    Sessions,
    Session,
}

/// Why a pairing code was refused.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RemotePairFailure {
    Expired,
    AlreadyUsed,
    WrongInstance { expected: String, found: String },
    RelayUnreachable,
    Unreadable,
    CameraDenied,
}

/// What the desktop's code says, shown before the phone pairs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RemotePairOffer {
    pub instance: String,
    pub fingerprint: String,
    pub expires: DateTime<Utc>,
}

/// Where pairing stands.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum RemotePairStep {
    #[default]
    Enter,
    Reading,
    Confirm(RemotePairOffer),
    Pairing,
    Failed(RemotePairFailure),
}

/// Where one listing stands.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum PhoneRemoteLoad {
    #[default]
    Loading,
    Ready,
    Offline,
    Refused,
    Failed(String),
}

/// The channel to the open desktop.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum RemoteLink {
    #[default]
    Connecting,
    Connected,
    Reconnecting {
        attempt: u32,
    },
    Offline,
    Gone,
    Revoked,
    KeyChanged,
}

/// What a press asks core's remote control to do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PhoneRemoteIntent {
    Scan,
    ReadCode(String),
    ConfirmPair {
        name: String,
    },
    Desktops,
    Connect(DeviceId),
    Unpair(DeviceId),
    Open(SessionId),
    Prompt {
        session: SessionId,
        text: String,
    },
    Stop(SessionId),
    Answer {
        question: QuestionId,
        answers: Vec<Vec<String>>,
    },
    Dismiss(QuestionId),
    Decide {
        permission: PermissionId,
        allow: bool,
    },
}

/// Everything the remote pages draw.
#[derive(Debug, Clone, Default)]
pub struct PhoneRemoteState {
    pub locale: Locale,
    pub now: DateTime<Utc>,
    pub screen: RemoteScreen,
    pub code: TextEdit,
    pub name: TextEdit,
    pub step: RemotePairStep,
    pub desktops: Vec<RemoteDesktopRow>,
    pub load: PhoneRemoteLoad,
    pub unpairing: Option<DeviceId>,
    pub desktop: Option<DeviceId>,
    pub link: RemoteLink,
    pub sessions: Vec<RemoteSessionRow>,
    pub sessions_load: PhoneRemoteLoad,
    pub session: Option<RemoteSession>,
    pub draft: TextEdit,
    pub reply: TextEdit,
    // Why: the options picked, one list per question of the pending form.
    pub chosen: Vec<Vec<String>>,
    // Why: the keys of the tool groups and reasoning blocks drawn open.
    pub open: Vec<String>,
    pub outbox: Vec<PhoneRemoteIntent>,
    pub paired: Option<RemotePairedDesktop>,
    pub fault: Option<RemoteActionFault>,
}

/// A host state that holds the remote pages' state.
pub trait PhoneRemoteHost: 'static {
    // Why: a host whose own bar draws the page's title and its way back
    // (the phone shell's chrome) says so, and the pages then draw neither;
    // a host with no bar leaves it false and each page heads itself.
    const CHROME: bool = false;

    fn remote(&mut self) -> &mut PhoneRemoteState;
}

fn take(edit: &mut TextEdit) -> String {
    let text = edit.text.trim().to_owned();
    *edit = TextEdit::default();
    text
}

impl PhoneRemoteState {
    pub fn send(&mut self, intent: PhoneRemoteIntent) {
        self.outbox.push(intent);
    }

    pub fn start_pairing(&mut self) {
        self.screen = RemoteScreen::Pair;
        self.step = RemotePairStep::Enter;
        self.code = TextEdit::default();
    }

    pub fn scan(&mut self) {
        self.step = RemotePairStep::Reading;
        self.send(PhoneRemoteIntent::Scan);
    }

    pub fn read_code(&mut self) {
        let code = self.code.text.trim().to_owned();
        if code.is_empty() {
            return;
        }
        self.step = RemotePairStep::Reading;
        self.send(PhoneRemoteIntent::ReadCode(code));
    }

    pub fn confirm_pair(&mut self) {
        let name = take(&mut self.name);
        self.step = RemotePairStep::Pairing;
        self.send(PhoneRemoteIntent::ConfirmPair { name });
    }

    pub fn cancel_pairing(&mut self) {
        self.step = RemotePairStep::Enter;
        self.screen = RemoteScreen::Desktops;
    }

    pub fn retry_pairing(&mut self) {
        self.step = RemotePairStep::Enter;
    }

    pub fn reload(&mut self) {
        match self.screen {
            RemoteScreen::Sessions | RemoteScreen::Session => {
                if let Some(desktop) = self.desktop.clone() {
                    self.link = RemoteLink::Connecting;
                    self.send(PhoneRemoteIntent::Connect(desktop));
                }
            },
            RemoteScreen::Pair | RemoteScreen::Desktops => {
                self.load = PhoneRemoteLoad::Loading;
                self.send(PhoneRemoteIntent::Desktops);
            },
        }
    }

    pub fn open_desktop(&mut self, desktop: DeviceId) {
        self.desktop = Some(desktop.clone());
        self.screen = RemoteScreen::Sessions;
        self.sessions_load = PhoneRemoteLoad::Loading;
        self.link = RemoteLink::Connecting;
        self.send(PhoneRemoteIntent::Connect(desktop));
    }

    pub fn ask_unpair(&mut self, desktop: DeviceId) {
        self.unpairing = Some(desktop);
    }

    pub fn keep_paired(&mut self) {
        self.unpairing = None;
    }

    pub fn unpair(&mut self) {
        if let Some(desktop) = self.unpairing.take() {
            self.send(PhoneRemoteIntent::Unpair(desktop));
        }
    }

    pub fn open_session(&mut self, session: SessionId) {
        self.screen = RemoteScreen::Session;
        self.chosen.clear();
        self.open.clear();
        self.send(PhoneRemoteIntent::Open(session));
    }

    pub const fn back(&mut self) {
        self.screen = match self.screen {
            RemoteScreen::Session => RemoteScreen::Sessions,
            RemoteScreen::Pair | RemoteScreen::Sessions | RemoteScreen::Desktops => {
                RemoteScreen::Desktops
            },
        };
    }
}
