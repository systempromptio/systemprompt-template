//! The Inbox destination: the shared inbox page fed from the library's
//! inbox, its unread count beside it in the drawer, and its presses turned
//! into asks of the host. [`model`] is the whole reading of an
//! [`InboxSnapshot`]; the host puts an [`InboxSlot`] under [`ID`] in the
//! shell's slots, and the asks find their notifications in its snapshot.

use std::time::SystemTime;

use chrono::{DateTime, Utc};
use systemprompt_mobile::{Feature, FeatureFault, FeaturePhase, InboxSnapshot};
use systemprompt_screens::governance::ago;
use systemprompt_screens::sidebar::bucket;
use systemprompt_screens::store::SessionId;
use systemprompt_ui_components::glyphs;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, Icon};

use super::{Destination, HostAction, PhoneShell, Route};
use crate::frame::SizeClass;
use crate::governance::PageLoad;
use crate::notifications::{InboxModel, Notice, NotificationIntent, Subject, inbox};
use crate::transcript::RowRef;

pub const ID: &str = "inbox";
pub const LABEL: &str = "Inbox";

const RUN_SUBJECTS: [&str; 2] = ["session", "run"];
const APPROVAL_SUBJECTS: [&str; 2] = ["approval", "call"];

/// What the Inbox destination reads: the library's latest snapshot, the
/// page read from it, and where each of its notices leads, in its order.
#[derive(Debug, Clone)]
pub struct InboxSlot {
    pub snapshot: InboxSnapshot,
    pub model: InboxModel,
    pub leads: Vec<Lead>,
}

impl InboxSlot {
    #[must_use]
    pub fn new(snapshot: InboxSnapshot, now: SystemTime) -> Self {
        Self {
            model: model(&snapshot, now),
            leads: leads(&snapshot),
            snapshot,
        }
    }
}

/// What a press in the inbox asks the host to do with the library's inbox.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InboxAsk {
    MarkRead(RowRef),
    MarkAllRead,
    Refresh,
    NextPage,
}

/// Where a notification leads, by the id its subject names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Lead {
    Run(String),
    Approval(String),
    Document(String),
    Feed,
}

impl Lead {
    /// The shell route it opens, in the Compose app's route forms.
    #[must_use]
    pub fn route(&self) -> Route {
        let under = |destination: &str, page: String| Route {
            destination: destination.to_owned(),
            page: Some(page),
        };
        match self {
            Self::Run(id) => under("runs", format!("run/{id}")),
            Self::Approval(id) => under("approvals", format!("request/{id}")),
            Self::Document(id) => under("documents", format!("document/{id}")),
            Self::Feed => Route::root(ID),
        }
    }

    // Why: the view's session subject is an engine session id; a run's
    // context id that does not parse as one is shown as the feed's.
    fn subject(&self) -> Subject {
        match self {
            Self::Run(id) => SessionId::parse(id).map_or(Subject::Feed, Subject::Session),
            Self::Approval(id) => Subject::Approval(RowRef(id.clone())),
            Self::Document(id) => Subject::Document(RowRef(id.clone())),
            Self::Feed => Subject::Feed,
        }
    }
}

// Why: the library's own rule (`destination_of`) is private to it; this
// follows it: a document the action names, else the first approval or run
// subject, else the feed. Ids are not validated here as the library does.
#[must_use]
pub fn lead(document: Option<&str>, subjects: &[(&str, &str)]) -> Lead {
    if let Some(document) = document {
        return Lead::Document(document.to_owned());
    }
    subjects
        .iter()
        .find_map(|(kind, id)| {
            if APPROVAL_SUBJECTS.contains(kind) {
                Some(Lead::Approval((*id).to_owned()))
            } else if RUN_SUBJECTS.contains(kind) {
                Some(Lead::Run((*id).to_owned()))
            } else {
                None
            }
        })
        .unwrap_or(Lead::Feed)
}

fn leads(snapshot: &InboxSnapshot) -> Vec<Lead> {
    snapshot
        .notifications
        .iter()
        .map(|n| {
            let document = n.action.document_id.as_ref().map(ToString::to_string);
            let subjects: Vec<(&str, &str)> = n
                .subjects
                .iter()
                .map(|s| (s.kind.as_str(), s.id.as_str()))
                .collect();
            lead(document.as_deref(), &subjects)
        })
        .collect()
}

/// The inbox page's model for `snapshot` at `now`: rows grouped by the
/// day of their last event, unread while no read time is held.
#[must_use]
pub fn model(snapshot: &InboxSnapshot, now: SystemTime) -> InboxModel {
    let now = DateTime::<Utc>::from(now);
    let today = now.date_naive();
    let notices = snapshot
        .notifications
        .iter()
        .zip(leads(snapshot))
        .map(|(n, to)| Notice {
            id: RowRef(n.id.as_str().to_owned()),
            title: n.title.clone(),
            body: n.body.clone(),
            day: bucket(today, n.last_event_at.date_naive()),
            ago: ago(n.last_event_at, now),
            unread: n.read_at.is_none(),
            subject: to.subject(),
        })
        .collect();
    InboxModel {
        load: load(&snapshot.phase),
        notices,
        unread: u64::try_from(snapshot.unread).unwrap_or(0),
        capped: snapshot.unread_capped,
        more: snapshot.has_next_page,
    }
}

// Why: the view has no empty, waiting or stale slot. An empty feed is a
// ready one with no rows (the page says so); a mark in flight keeps the
// list; a feed kept after a failed refresh shows what it holds, offline
// when the instance was out of reach (the frame's strip says that) and
// ready otherwise, so the time and fault of a stale feed are not drawn.
#[must_use]
pub fn load(phase: &FeaturePhase) -> PageLoad {
    match phase {
        FeaturePhase::Loading => PageLoad::Loading,
        FeaturePhase::Empty | FeaturePhase::Content | FeaturePhase::Waiting => PageLoad::Ready,
        FeaturePhase::Stale {
            fault: FeatureFault::Network { .. },
            ..
        } => PageLoad::Offline,
        FeaturePhase::Stale { .. } => PageLoad::Ready,
        FeaturePhase::Error { fault } => PageLoad::Failed {
            cause: cause(fault).to_owned(),
        },
    }
}

// Why: a policy refusal is drawn as a failure with its words, since the
// view's refusal needs the rule and source the library does not report.
#[must_use]
pub const fn cause(fault: &FeatureFault) -> &'static str {
    match fault {
        FeatureFault::CredentialRefused => {
            "The instance no longer accepts this sign-in. Sign in again."
        },
        FeatureFault::Forbidden { .. } => "This account may not read the inbox.",
        FeatureFault::PolicyDenied => "A policy of the instance refuses the inbox.",
        FeatureFault::NotFound { .. } => "The instance holds no inbox for this account.",
        FeatureFault::Limit { .. } => "The instance is limiting requests. Try again shortly.",
        FeatureFault::BelowMinimumVersion => {
            "This app is older than the instance accepts. Update it."
        },
        FeatureFault::Network { .. } => "The instance could not be reached.",
        FeatureFault::Protocol { .. } => "The instance answered in a way this app cannot read.",
    }
}

fn slot(shell: &PhoneShell) -> Option<&InboxSlot> {
    shell.slots.get::<InboxSlot>(ID)
}

fn open(shell: &mut PhoneShell, row: RowRef) {
    let found = slot(shell).and_then(|slot| {
        let at = slot.model.notices.iter().position(|n| n.id == row)?;
        let unread = slot.model.notices.get(at)?.unread;
        Some((slot.leads.get(at)?.route(), unread))
    });
    let Some((route, unread)) = found else {
        return;
    };
    if unread {
        shell.ask(HostAction::Inbox(InboxAsk::MarkRead(row)));
    }
    shell.open(route);
}

fn send(shell: &mut PhoneShell, intent: NotificationIntent) {
    match intent {
        NotificationIntent::Open(row) => open(shell, row),
        NotificationIntent::MarkRead(row) => shell.ask(HostAction::Inbox(InboxAsk::MarkRead(row))),
        NotificationIntent::MarkAllRead => shell.ask(HostAction::Inbox(InboxAsk::MarkAllRead)),
        NotificationIntent::Refresh => shell.ask(HostAction::Inbox(InboxAsk::Refresh)),
        NotificationIntent::LoadMore => shell.ask(HostAction::Inbox(InboxAsk::NextPage)),
        // Why: the one access the inbox can ask the phone for is push.
        NotificationIntent::AskForAccess => shell.ask(HostAction::RequestPushToken),
    }
}

/// The Inbox destination, listed in `destinations::ALL` as `&inbox::INBOX`.
#[derive(Debug, Clone, Copy)]
pub struct Inbox;

pub static INBOX: Inbox = Inbox;

impl Destination for Inbox {
    fn id(&self) -> &'static str {
        ID
    }

    fn feature(&self) -> Feature {
        Feature::Inbox
    }

    fn label(&self) -> &'static str {
        LABEL
    }

    fn icon(&self) -> &'static Icon {
        &glyphs::INBOX
    }

    fn count(&self, shell: &PhoneShell) -> Option<u64> {
        slot(shell).map(|slot| slot.model.unread).filter(|n| *n > 0)
    }

    fn page(&self, t: &Tokens, shell: &PhoneShell, _route: &Route, size: SizeClass) -> El {
        let waiting = InboxModel::default();
        let model = slot(shell).map_or(&waiting, |slot| &slot.model);
        inbox(t, model, size, send)
    }
}
