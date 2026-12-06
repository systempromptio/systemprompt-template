//! What a press or a key in the inbox asks for.

use systemprompt_ui_components::reference::Reference;

use super::group::{InboxFilter, NoticeSource};
use crate::row::RowRef;

/// What a press or a key in the inbox asks the section to do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NotificationIntent {
    Open(RowRef),
    MarkRead(RowRef),
    MarkAllRead,
    Refresh,
    LoadMore,
    AskForAccess,
    AllowPush,
    OpenPushSettings,
    RegisterPush,
    RevokePush,
    RetryMark,
    RetryOpening,
    CloseOpening,
    Filter(InboxFilter),
    ToggleSource(NoticeSource),
    ToggleGroup(String),
    MarkGroupRead(String),
    ToggleHideRead,
    // Why: a conversation or person a notice names, opened where the host
    // keeps it.
    OpenReference(Reference),
}

impl NotificationIntent {
    #[must_use]
    pub fn open_reference(row: RowRef) -> Self {
        let RowRef(text) = row;
        Self::OpenReference(Reference::from_row(&text))
    }
}
