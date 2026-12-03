//! What a press or a key in the inbox asks for.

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
}
