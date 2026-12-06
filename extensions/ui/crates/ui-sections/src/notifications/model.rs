//! What the inbox views read.
//!
//! A notification as a row with the day it falls under and its age, where a
//! mark of it stands, the one line about this device's push notifications and
//! where an opened notification leads. The host maps what it holds onto these;
//! nothing here reads core.

use systemprompt_ui_components::locale::{Elapsed, Locale};

use super::group::{self, InboxEntry, InboxFilter, NoticeSource, Provenance};
use crate::row::RowRef;

/// The day a notification is listed under.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum NoticeDay {
    Today,
    Yesterday,
    PreviousWeek,
    PreviousMonth,
    Older,
}

/// What a notification opens.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Subject {
    Session(RowRef),
    Approval(RowRef),
    Document(RowRef),
    Feed,
}

/// One row of the inbox.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Notice {
    pub id: RowRef,
    pub title: String,
    pub body: String,
    pub day: NoticeDay,
    pub ago: Elapsed,
    pub unread: bool,
    pub subject: Subject,
    pub from: Provenance,
}

/// Where a mark of one notice stands: none in flight, one in flight (the
/// row drawn read already), or one the instance refused (the row drawn as
/// it was, with the refusal and a retry).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum NoticeMark {
    #[default]
    Settled,
    Marking,
    Refused,
}

/// Where this device's push notifications stand, as the feed's one banner
/// says it: the permission first, then the registration of its token.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PushBanner {
    // Why: the system has not asked yet; Allow shows its prompt.
    Ask,
    // Why: the person refused; the way back is the system's settings.
    Denied,
    Unavailable,
    // Why: allowed, with a provider, and not registered yet.
    Ready,
    Registering,
    Registered { provider: String, ago: Elapsed },
    Revoked { can_register: bool },
    Failed { cause: String, can_register: bool },
    // Why: the token the system gave was refused before it was sent.
    Refused,
}

/// Where opening one notification by its id stands, until it leads on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NotificationOpening {
    Resolving,
    Unknown,
    Unavailable { destination: String },
    Failed { cause: String },
}

/// Where the feed's read stands.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum FeedLoad {
    #[default]
    Loading,
    Ready,
    Empty,
    Failed {
        cause: String,
    },
    // Why: rows kept after a read that failed, with when they were fresh.
    Stale {
        since: Elapsed,
        cause: String,
    },
    Refused {
        reason: String,
    },
}

/// The inbox page's model: the read's state, the rows newest first, the unread
/// count (`capped` when the instance counts no further, said only in the
/// count's label) and whether older rows remain.
///
/// `marks` names the rows whose mark is not settled, `action_failed` the cause
/// of the last mark the instance refused, `push` the banner (none where the
/// host has no push) and `opening` a notification being opened by its id;
/// `locale` is the language the page speaks.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct InboxModel {
    pub load: FeedLoad,
    pub notices: Vec<Notice>,
    pub unread: u64,
    pub capped: bool,
    pub more: bool,
    pub marks: Vec<(RowRef, NoticeMark)>,
    pub action_failed: Option<String>,
    pub push: Option<PushBanner>,
    pub opening: Option<NotificationOpening>,
    pub locale: Locale,
    pub filter: InboxFilter,
    pub picked: Vec<NoticeSource>,
    pub expanded: Vec<String>,
    pub hide_read: bool,
}

impl InboxModel {
    #[must_use]
    pub fn mark(&self, id: &RowRef) -> NoticeMark {
        self.marks
            .iter()
            .find(|(row, _)| row == id)
            .map_or(NoticeMark::Settled, |(_, mark)| *mark)
    }

    #[must_use]
    pub fn entries(&self) -> Vec<InboxEntry> {
        group::group(&group::visible(
            &self.notices,
            self.filter,
            &self.picked,
            self.hide_read,
        ))
    }

    #[must_use]
    pub fn sources(&self) -> Vec<NoticeSource> {
        group::sources_present(&self.notices)
    }

    #[must_use]
    pub fn expanded(&self, key: &str) -> bool {
        self.expanded.iter().any(|k| k == key)
    }
}
