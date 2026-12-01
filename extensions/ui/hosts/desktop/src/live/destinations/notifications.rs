//! Notifications as a destination: the inbox page, drawn from the
//! notifications extension's inbox (core polls the instance's feed), with
//! marks sent to the instance and drawn in flight until it answers. Listed
//! in the sidebar once the instance's manifest admits the extension, with
//! the unread count; disabled with its reason when the manifest leaves it
//! out; absent while no manifest has said.
//!
//! This host has no push, so no push banner is drawn. The inbox is drawn in
//! the working pane (`work::view`). A notification about a session this
//! window lists opens that session in the centre; any other is pushed on
//! the pane over the inbox, which marks it read and says this window offers
//! nothing for it to lead to.

use chrono::{DateTime, Local, NaiveDate, Utc};
use systemprompt_harness::client::screen::destinations::{DestinationAdmission, NotAdmittedReason};
use systemprompt_harness::client::screen::governance::{Ago, ago};
use systemprompt_harness::client::screen::sidebar::{SessionList, bucket};
use systemprompt_harness::members::notifications::{
    FeedStatus, Inbox, Notification, NotificationId,
};
use systemprompt_ui_views::components::glyphs as kit_glyphs;
use systemprompt_ui_views::frame::work::DestinationView;
use systemprompt_ui_views::frame::{Destination, admission_reason};
use systemprompt_ui_views::governance::PageLoad;
use systemprompt_ui_views::notifications::{InboxModel, Notice, NoticeMark, NotificationOpening};
use systemprompt_ui_views::transcript::RowRef;

use super::super::{LiveApp, work};
pub use super::notice_intents::{intent, read, run, show};
pub(super) use super::notice_rows::{failing_words, row_of, subject};

pub const ID: &str = "notifications";
const LABEL: &str = "Notifications";
const NOT_SERVED: &str = "This instance has no notifications feed.";
const WITHHELD: &str = "Notifications are not enabled for this device.";
const ELSEWHERE: &str = "a page on the instance";

/// What the inbox asks the services to do.
#[derive(Debug, Clone)]
pub enum NoticeEffect {
    Refresh,
    // Why: `row` names the one notice a mark is for; `None` is Mark all read.
    Mark {
        row: Option<RowRef>,
        ids: Vec<NotificationId>,
    },
    LoadOlder,
}

/// What comes back: the inbox as the extension holds it, and the
/// instance's word on a mark or a page of older notices.
#[derive(Debug, Clone)]
pub enum NoticeEvent {
    Inbox(Inbox),
    Marked {
        row: Option<RowRef>,
        result: Result<(), String>,
    },
    Older(Result<(), String>),
}

/// What Retry sends again: one notice's mark, Mark all read, or the read
/// of older notices.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Retry {
    One(RowRef),
    All,
    Older,
}

/// The inbox as this window holds it.
#[derive(Debug, Clone, Default)]
pub struct Notices {
    pub inbox: Option<Inbox>,
    pub marks: Vec<(RowRef, NoticeMark)>,
    pub action_failed: Option<String>,
    // Why: the last mark the instance refused, sent again by Retry.
    pub retry: Option<Retry>,
    // Why: when the feed last answered, for the stale line after a failure.
    pub fresh: Option<DateTime<Utc>>,
    // Why: the notice the pane shows, one that is not about a session this
    // window lists.
    pub opening: Option<RowRef>,
}

impl Notices {
    #[must_use]
    pub fn mark(&self, row: &RowRef) -> NoticeMark {
        self.marks
            .iter()
            .find(|(r, _)| r == row)
            .map_or(NoticeMark::Settled, |(_, mark)| *mark)
    }

    pub(super) fn set_mark(&mut self, row: &RowRef, mark: NoticeMark) {
        self.marks.retain(|(r, _)| r != row);
        if mark != NoticeMark::Settled {
            self.marks.push((row.clone(), mark));
        }
    }

    pub(super) fn find(&self, row: &RowRef) -> Option<&Notification> {
        self.inbox
            .as_ref()?
            .items()
            .iter()
            .find(|n| n.id.as_str() == row.0)
    }

    // Why: the opening page follows the notice's mark: in flight while it
    // is marked, failed with the instance's cause when the mark is refused,
    // unknown once the feed no longer holds it, and otherwise it says this
    // window offers nothing for it to lead to.
    #[must_use]
    pub fn opening(&self) -> Option<NotificationOpening> {
        let row = self.opening.as_ref()?;
        let Some(notice) = self.find(row) else {
            return Some(NotificationOpening::Unknown);
        };
        // Why: a notice about nothing leads nowhere, so its detail is the
        // row alone once its mark has settled.
        let plain = notice.subjects.is_empty();
        Some(match self.mark(row) {
            NoticeMark::Settled if plain => return None,
            NoticeMark::Marking => NotificationOpening::Resolving,
            NoticeMark::Refused => NotificationOpening::Failed {
                cause: self.action_failed.clone().unwrap_or_default(),
            },
            NoticeMark::Settled => NotificationOpening::Unavailable {
                destination: ELSEWHERE.to_owned(),
            },
        })
    }

    // Why: the instance's count, less the notices whose mark is in flight,
    // which the inbox already draws read.
    #[must_use]
    pub fn unread(&self) -> u64 {
        let Some(inbox) = &self.inbox else {
            return 0;
        };
        let marking = inbox
            .items()
            .iter()
            .filter(|n| n.read_at.is_none() && self.mark(&row_of(&n.id)) == NoticeMark::Marking)
            .count();
        inbox
            .unread()
            .count
            .saturating_sub(u64::try_from(marking).unwrap_or(u64::MAX))
    }

    #[must_use]
    pub fn load(&self, now: DateTime<Utc>) -> PageLoad {
        let Some(inbox) = &self.inbox else {
            return PageLoad::Loading;
        };
        let empty = inbox.items().is_empty();
        match inbox.status() {
            FeedStatus::Withheld => PageLoad::Failed {
                cause: WITHHELD.to_owned(),
            },
            FeedStatus::Connecting => PageLoad::Loading,
            FeedStatus::NotServed => PageLoad::Failed {
                cause: NOT_SERVED.to_owned(),
            },
            FeedStatus::Live { .. } if empty => PageLoad::Empty,
            FeedStatus::Live { .. } => PageLoad::Ready,
            FeedStatus::Failing { kind, .. } if empty => PageLoad::Failed {
                cause: failing_words(kind).to_owned(),
            },
            FeedStatus::Failing { kind, .. } => PageLoad::Stale {
                since: self.fresh.map_or(Ago::JustNow, |at| ago(at, now)),
                cause: failing_words(kind).to_owned(),
            },
        }
    }

    #[must_use]
    pub fn model(
        &self,
        sessions: &SessionList,
        now: DateTime<Utc>,
        today: NaiveDate,
    ) -> InboxModel {
        let Some(inbox) = &self.inbox else {
            return InboxModel::default();
        };
        let notices = inbox
            .items()
            .iter()
            .map(|n| Notice {
                id: row_of(&n.id),
                title: n.title.clone(),
                body: n.body.clone(),
                day: bucket(today, n.created_at.with_timezone(&Local).date_naive()),
                ago: ago(n.created_at, now),
                unread: n.read_at.is_none(),
                subject: subject(n, sessions),
            })
            .collect();
        InboxModel {
            load: self.load(now),
            notices,
            unread: self.unread(),
            capped: inbox.unread().capped,
            more: inbox.older_cursor().is_some(),
            marks: self.marks.clone(),
            action_failed: self.action_failed.clone(),
            push: None,
            opening: self.opening(),
        }
    }

    // Why: a mark leaves the row drawn read at once; a later inbox that
    // holds it read settles it.
    pub(super) fn heard_inbox(&mut self, inbox: Inbox) {
        if let FeedStatus::Live { refreshed_at } = inbox.status() {
            self.fresh = Some(refreshed_at);
        }
        self.marks.retain(|(row, mark)| {
            *mark != NoticeMark::Marking
                || inbox
                    .items()
                    .iter()
                    .any(|n| n.id.as_str() == row.0 && n.read_at.is_none())
        });
        self.inbox = Some(inbox);
    }

    pub(super) fn marked(&mut self, row: Option<RowRef>, result: Result<(), String>) {
        let marking: Vec<RowRef> = match &row {
            Some(r) => vec![r.clone()],
            None => self
                .marks
                .iter()
                .filter(|(_, m)| *m == NoticeMark::Marking)
                .map(|(r, _)| r.clone())
                .collect(),
        };
        match result {
            Ok(()) => {
                for r in &marking {
                    self.set_mark(r, NoticeMark::Settled);
                }
                self.action_failed = None;
                self.retry = None;
            },
            Err(cause) => {
                for r in &marking {
                    self.set_mark(r, NoticeMark::Refused);
                }
                self.action_failed = Some(cause);
                self.retry = Some(row.map_or(Retry::All, Retry::One));
            },
        }
    }
}

// Why: The sidebar's entry: enabled with the unread count once the manifest
// admits notifications, disabled with its reason when the manifest leaves
// them out, absent while no manifest has said.
#[must_use]
pub fn entry(app: &LiveApp) -> Option<Destination> {
    let admission = admission(app);
    if admission == DestinationAdmission::Unstated {
        return None;
    }
    let admitted = admission == DestinationAdmission::Admitted;
    let unread = app.notices.unread();
    Some(Destination {
        id: ID.to_owned(),
        label: LABEL.to_owned(),
        icon: &kit_glyphs::INBOX,
        count: (admitted && unread > 0).then_some(unread),
        selected: is_open(app),
        unavailable: admission_reason(admission),
    })
}

// Why: the manifest alone admits notifications; unstated until it says.
#[must_use]
pub fn admission(app: &LiveApp) -> DestinationAdmission {
    match app.admissions.enabled.as_ref() {
        None => DestinationAdmission::Unstated,
        Some(listed) if listed.iter().any(|id| id == ID) => DestinationAdmission::Admitted,
        Some(_) => DestinationAdmission::NotAdmitted(NotAdmittedReason::ExtensionNotAdmitted),
    }
}

#[must_use]
pub fn admitted(app: &LiveApp) -> bool {
    admission(app) == DestinationAdmission::Admitted
}

// Why: the inbox shows in the working pane, its list or a notice.
#[must_use]
pub fn is_open(app: &LiveApp) -> bool {
    work::shows(app, DestinationView::Inbox)
}
