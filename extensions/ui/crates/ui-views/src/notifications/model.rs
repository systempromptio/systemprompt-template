//! What the inbox reads. Core's inbox machine publishes the notifications,
//! the unread count and whether it is capped (`InboxState`), and where a
//! notification leads (`inbox::Destination`); it has no screen model that
//! buckets rows by day or ages them, so the host reduces each notification
//! to a [`Notice`] with the sidebar's `DayBucket` and governance's `Ago`.

use systemprompt_screens::governance::Ago;
use systemprompt_screens::sidebar::DayBucket;
use systemprompt_screens::store::SessionId;
use systemprompt_ui_components::locale::Locale;

use crate::frame::work::Place;
use crate::governance::PageLoad;
use crate::transcript::RowRef;

/// What a notification opens.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Subject {
    Session(SessionId),
    Approval(RowRef),
    Document(RowRef),
    // Why: a message posted in a conversation: the row opens the thread in
    // Messages and says so in place of repeating the message.
    Conversation(RowRef),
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
    // Why: The system has not asked yet; Allow shows its prompt.
    Ask,
    // Why: The person refused; the way back is the system's settings.
    Denied,
    Unavailable,
    // Why: Allowed, with a provider, and not registered yet.
    Ready,
    Registering,
    Registered { provider: String, ago: Ago },
    Revoked { can_register: bool },
    Failed { cause: String, can_register: bool },
    // Why: The token the system gave was refused before it was sent.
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
    pub load: PageLoad,
    pub notices: Vec<Notice>,
    pub unread: u64,
    pub capped: bool,
    pub more: bool,
    pub marks: Vec<(RowRef, NoticeMark)>,
    pub action_failed: Option<String>,
    pub push: Option<PushBanner>,
    pub opening: Option<NotificationOpening>,
    pub locale: Locale,
    // Why: in the centre the page keeps a gutter of its own; the pane's
    // frame gives it one.
    pub place: Place,
}

impl InboxModel {
    #[must_use]
    pub fn mark(&self, id: &RowRef) -> NoticeMark {
        self.marks
            .iter()
            .find(|(row, _)| row == id)
            .map_or(NoticeMark::Settled, |(_, mark)| *mark)
    }
}
