//! The line a live session says about itself, one per state.

use systemprompt_ui_components::locale::{Catalogue, Locale};

use super::words::CollabWords as W;

/// What the session says: the web workspace's status words, typed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CollabNotice {
    Connecting,
    Saved,
    Saving,
    Unsaved,
    Contended,
    CatchingUp,
    Reconnecting,
    Offline { waiting: usize },
    Refused,
    AccessChanged,
    Revoked,
    Unavailable,
    ReadOnly,
    CommentOnly,
}

impl CollabNotice {
    #[must_use]
    pub fn say(self, locale: Locale) -> String {
        match self {
            Self::Offline { waiting } if waiting > 0 => {
                W::OfflineWaiting.say(locale, &[("count", &waiting.to_string())])
            },
            other => other.word().text(locale).to_owned(),
        }
    }

    pub(super) const fn word(self) -> W {
        match self {
            Self::Connecting => W::Connecting,
            Self::Saved => W::Saved,
            Self::Saving => W::Saving,
            Self::Unsaved => W::Unsaved,
            Self::Contended => W::Contended,
            Self::CatchingUp => W::CatchingUp,
            Self::Reconnecting => W::Reconnecting,
            Self::Offline { .. } => W::Offline,
            Self::Refused => W::Refused,
            Self::AccessChanged => W::AccessChanged,
            Self::Revoked => W::Revoked,
            Self::Unavailable => W::Unavailable,
            Self::ReadOnly => W::ReadOnly,
            Self::CommentOnly => W::CommentOnly,
        }
    }
}
