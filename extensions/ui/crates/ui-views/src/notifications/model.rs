//! What the inbox reads. Core's inbox machine publishes the notifications,
//! the unread count and whether it is capped (`InboxState`), and where a
//! notification leads (`inbox::Destination`); it has no screen model that
//! buckets rows by day or ages them, so the host reduces each notification
//! to a [`Notice`] with the sidebar's `DayBucket` and governance's `Ago`.

use systemprompt_engine::store::SessionId;
use systemprompt_harness::client::screen::governance::Ago;
use systemprompt_harness::client::screen::sidebar::DayBucket;

use crate::frame::shared_title;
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
/// unread count (`capped` when the instance counts no further) and the row
/// being opened, whose title flies to its subject.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct InboxModel {
    pub load: PageLoad,
    pub notices: Vec<Notice>,
    pub unread: u64,
    pub capped: bool,
    pub more: bool,
}

// Why: a session's title already flies between its sidebar row and the
// session header under the frame's shared id; a notice about a session
// carries the same id, so opening it lands on the same header title. The
// other subjects name their own id for the surface that shows them.
#[must_use]
pub fn subject_match(subject: &Subject) -> Option<String> {
    match subject {
        Subject::Session(id) => Some(shared_title(id)),
        Subject::Approval(id) => Some(format!("approval/{}", id.as_str())),
        Subject::Document(id) => Some(format!("document/{}", id.as_str())),
        Subject::Feed => None,
    }
}
