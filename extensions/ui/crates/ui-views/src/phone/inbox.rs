//! The Inbox destination: the shared inbox page fed from the library's
//! inbox, its unread count beside it in the drawer, and its presses turned
//! into asks of the host. [`model`] is the reading of an [`InboxSnapshot`]'s
//! feed; the push line and a notification being opened are read with the
//! shell's platform and session at draw time (`inbox_flow`). The host puts
//! the snapshot in through [`receive`]; the asks find their notifications
//! in it.

use std::time::SystemTime;

use chrono::{DateTime, Utc};
use systemprompt_mobile::{Destination as Place, Feature, FeatureFault, InboxSnapshot};
use systemprompt_screens::governance::ago;
use systemprompt_screens::sidebar::bucket;
use systemprompt_ui_components::glyphs;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, Icon};

pub use super::inbox_flow::{follow, permission_changed, receive, token_issued};

use super::inbox_flow::{dispatch, page_model};
use super::phase::page_load;
use super::{Destination, PhoneShell, Route};
use crate::frame::SizeClass;
use crate::governance::PageLoad;
use crate::notifications::{InboxModel, Notice, NoticeMark, Subject, inbox, opening};
use crate::transcript::RowRef;

pub const ID: &str = "inbox";
pub const LABEL: &str = "Inbox";
pub const OPENING_PAGE: &str = "notification/";

/// What the Inbox destination holds: the library's latest snapshot and
/// when it arrived, the notification being opened by its id, and whether
/// its resolve and this device's push token were asked for.
#[derive(Debug, Clone)]
pub struct InboxSlot {
    pub snapshot: InboxSnapshot,
    pub at: SystemTime,
    pub opening: Option<RowRef>,
    pub token_asked: bool,
}

impl InboxSlot {
    #[must_use]
    pub const fn new(snapshot: InboxSnapshot, at: SystemTime) -> Self {
        Self {
            snapshot,
            at,
            opening: None,
            token_asked: false,
        }
    }
}

/// What a press in the inbox asks the host to do with the library's inbox.
/// `RegisterPush` carries the provider's token, never logged.
#[derive(Clone, PartialEq, Eq)]
pub enum InboxAsk {
    MarkRead(RowRef),
    MarkAllRead,
    Refresh,
    NextPage,
    Resolve(RowRef),
    ClearResolution(RowRef),
    RegisterPush(String),
    RevokePush,
    RetryMark,
}

impl std::fmt::Debug for InboxAsk {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::MarkRead(row) => f.debug_tuple("MarkRead").field(row).finish(),
            Self::MarkAllRead => f.write_str("MarkAllRead"),
            Self::Refresh => f.write_str("Refresh"),
            Self::NextPage => f.write_str("NextPage"),
            Self::Resolve(row) => f.debug_tuple("Resolve").field(row).finish(),
            Self::ClearResolution(row) => f.debug_tuple("ClearResolution").field(row).finish(),
            Self::RegisterPush(_) => f.write_str("RegisterPush"),
            Self::RevokePush => f.write_str("RevokePush"),
            Self::RetryMark => f.write_str("RetryMark"),
        }
    }
}

/// Where a resolved notification leads, by the id the library resolved.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Lead {
    Run(String),
    Approval(String),
    Document(String),
    Feed,
}

impl Lead {
    /// Where the library's resolve says a notification leads; none for a
    /// notification it cannot place.
    #[must_use]
    pub fn of(place: &Place) -> Option<Self> {
        match place {
            Place::Run(id) => Some(Self::Run(id.as_str().to_owned())),
            Place::Approval(id) => Some(Self::Approval(id.as_str().to_owned())),
            Place::Document(id) => Some(Self::Document(id.as_str().to_owned())),
            Place::Feed => Some(Self::Feed),
            Place::Unknown => None,
        }
    }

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

    /// What it leads to, in the words the unavailable line uses.
    #[must_use]
    pub const fn words(&self) -> &'static str {
        match self {
            Self::Run(_) => "a run",
            Self::Approval(_) => "an approval",
            Self::Document(_) => "a document",
            Self::Feed => "the inbox",
        }
    }
}

/// The page that opens notification `id` by its id.
#[must_use]
pub fn opening_route(id: &RowRef) -> Route {
    Route {
        destination: ID.to_owned(),
        page: Some(format!("{OPENING_PAGE}{}", id.as_str())),
    }
}

/// The notification a route opens by its id, if it is such a page.
#[must_use]
pub fn opened_by(route: &Route) -> Option<RowRef> {
    let page = route.page.as_deref()?;
    let id = page.strip_prefix(OPENING_PAGE)?;
    (route.destination == ID && !id.is_empty()).then(|| RowRef(id.to_owned()))
}

/// The feed part of the inbox page for `snapshot` at `now`: rows grouped
/// by the day of their last event, unread while no read time is held, each
/// mark in flight or refused, and the cause of the last refused mark.
#[must_use]
pub fn model(snapshot: &InboxSnapshot, now: SystemTime) -> InboxModel {
    let at = DateTime::<Utc>::from(now);
    let today = at.date_naive();
    // Why: where a notification leads is the library's resolve, made when it
    // is opened; the phone draws no toasts, the one reader of a subject.
    let notices = snapshot
        .notifications
        .iter()
        .map(|n| Notice {
            id: RowRef(n.id.as_str().to_owned()),
            title: n.title.clone(),
            body: n.body.clone(),
            day: bucket(today, n.last_event_at.date_naive()),
            ago: ago(n.last_event_at, at),
            unread: n.read_at.is_none(),
            subject: Subject::Feed,
        })
        .collect();
    let mut marks: Vec<(RowRef, NoticeMark)> = snapshot
        .marking
        .iter()
        .flat_map(|marking| marking.ids.iter())
        .map(|id| (RowRef(id.as_str().to_owned()), NoticeMark::Marking))
        .collect();
    // Why: a mark sent again after a refusal is in flight, so a row already
    // marking is not also drawn refused.
    for id in snapshot
        .action_fault
        .iter()
        .flat_map(|failed| failed.marking.ids.iter())
    {
        let row = RowRef(id.as_str().to_owned());
        if !marks.iter().any(|(held, _)| *held == row) {
            marks.push((row, NoticeMark::Refused));
        }
    }
    InboxModel {
        load: page_load(&snapshot.phase, now, cause),
        notices,
        unread: u64::try_from(snapshot.unread).unwrap_or(0),
        capped: snapshot.unread_capped,
        more: snapshot.has_next_page,
        marks,
        action_failed: snapshot
            .action_fault
            .as_ref()
            .map(|failed| cause(&failed.fault).to_owned()),
        push: None,
        opening: None,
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
        let slot = shell.slots.get::<InboxSlot>(ID)?;
        u64::try_from(slot.snapshot.unread).ok().filter(|n| *n > 0)
    }

    fn page(&self, t: &'static Tokens, shell: &PhoneShell, route: &Route, size: SizeClass) -> El {
        let model = page_model(shell);
        match (opened_by(route), &model.opening) {
            (Some(_), Some(state)) => opening(t, state, size, dispatch),
            _ => inbox(t, &model, size, dispatch),
        }
    }
}

#[must_use]
pub fn waiting() -> InboxModel {
    InboxModel {
        load: PageLoad::Loading,
        ..InboxModel::default()
    }
}
