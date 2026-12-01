//! What a notification reads as: the words for a feed that cannot be read,
//! its row reference, and the session it opens when this window lists it.

use systemprompt_device::view::SyncErrorKind;
use systemprompt_engine::store::SessionId;
use systemprompt_harness::client::screen::sidebar::SessionList;
use systemprompt_harness::members::notifications::{Notification, NotificationId};
use systemprompt_ui_views::notifications::Subject;
use systemprompt_ui_views::transcript::RowRef;

const SESSION_SUBJECTS: [&str; 2] = ["session", "run"];

pub(super) fn failing_words(kind: SyncErrorKind) -> &'static str {
    match kind {
        SyncErrorKind::Unreachable => "The instance cannot be reached.",
        SyncErrorKind::RateLimited => {
            "The instance asked this device to wait before reading again."
        },
        SyncErrorKind::Refused | SyncErrorKind::HarnessNotEnabledForUser => {
            "The instance refused to share your notifications."
        },
        SyncErrorKind::HarnessHostWithheld => "The instance does not serve this app.",
        SyncErrorKind::KeyChanged
        | SyncErrorKind::BadSignature
        | SyncErrorKind::Stale
        | SyncErrorKind::Invalid
        | SyncErrorKind::Insecure
        | SyncErrorKind::Service => "The instance's answer could not be read.",
    }
}

pub(super) fn row_of(id: &NotificationId) -> RowRef {
    RowRef(id.as_str().to_owned())
}

// Why: an instance's session or run is opened here only when it is one of
// the sessions this window lists; anything else stays in the feed.
pub(super) fn subject(notification: &Notification, sessions: &SessionList) -> Subject {
    notification
        .subjects
        .iter()
        .filter(|s| SESSION_SUBJECTS.contains(&s.kind.as_str()))
        .find_map(|s| {
            SessionId::parse(&s.id)
                .ok()
                .filter(|id| sessions.contains(id))
        })
        .map_or(Subject::Feed, Subject::Session)
}
