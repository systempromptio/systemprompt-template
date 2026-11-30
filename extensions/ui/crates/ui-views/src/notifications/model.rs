//! What the inbox reads. Core's inbox machine publishes the notifications,
//! the unread count and whether it is capped (`InboxState`), and where a
//! notification leads (`inbox::Destination`); it has no screen model that
//! buckets rows by day or ages them, so the host reduces each notification
//! to a [`Notice`] with the sidebar's `DayBucket` and governance's `Ago`.

use systemprompt_engine::store::SessionId;
use systemprompt_harness::client::screen::governance::Ago;
use systemprompt_harness::client::screen::sidebar::DayBucket;

use crate::governance::PageLoad;
use crate::transcript::RowRef;

/// What a notification opens.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Subject {
    Session(SessionId),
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
    pub day: DayBucket,
    pub ago: Ago,
    pub unread: bool,
    pub subject: Subject,
}

/// The inbox page's model: the read's state, the rows newest first, the
/// unread count (`capped` when the instance counts no further, said only in
/// the count's label) and whether older rows remain.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct InboxModel {
    pub load: PageLoad,
    pub notices: Vec<Notice>,
    pub unread: u64,
    pub capped: bool,
    pub more: bool,
}

