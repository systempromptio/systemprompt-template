//! The line a live session says about its status, one per state.

use systemprompt_drive::collab::session::CollabStatus;
use systemprompt_ui_components::locale::{Catalogue, Locale};

use super::words::CollabWords as W;

/// The web workspace's status words for a session's [`CollabStatus`].
pub trait CollabStatusWords {
    fn say(self, locale: Locale) -> String;
}

impl CollabStatusWords for CollabStatus {
    fn say(self, locale: Locale) -> String {
        match self {
            Self::Offline { waiting } if waiting > 0 => {
                W::OfflineWaiting.say(locale, &[("count", &waiting.to_string())])
            },
            other => word(other).text(locale).to_owned(),
        }
    }
}

const fn word(status: CollabStatus) -> W {
    match status {
        CollabStatus::Connecting => W::Connecting,
        CollabStatus::Saved => W::Saved,
        CollabStatus::Saving => W::Saving,
        CollabStatus::Unsaved => W::Unsaved,
        CollabStatus::Contended => W::Contended,
        CollabStatus::CatchingUp => W::CatchingUp,
        CollabStatus::Reconnecting => W::Reconnecting,
        CollabStatus::Offline { .. } => W::Offline,
        CollabStatus::Refused => W::Refused,
        CollabStatus::AccessChanged => W::AccessChanged,
        CollabStatus::Revoked => W::Revoked,
        CollabStatus::Unavailable => W::Unavailable,
        CollabStatus::ReadOnly => W::ReadOnly,
        CollabStatus::CommentOnly => W::CommentOnly,
    }
}
