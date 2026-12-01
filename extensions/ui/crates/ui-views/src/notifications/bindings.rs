//! Every inbox intent on a key or in the command palette, in the table
//! shape the transcript's uses. Asking for access and the push controls are
//! a table of their own, `push_bindings`, which only a host that draws them
//! (a phone) lists, so the desktop's palette offers nothing that acts on
//! nothing.

use super::{NotificationIntent, strings};
use crate::transcript::{Binding, IntoMake, Make, chord, palette};

impl IntoMake<Self> for NotificationIntent {
    fn into_make(self) -> Make<Self> {
        Make::Plain(self)
    }
}

#[must_use]
pub fn notification_bindings() -> Vec<Binding<NotificationIntent>> {
    vec![
        chord(NotificationIntent::Open, "Enter"),
        palette(NotificationIntent::Open, strings::CMD_OPEN),
        chord(NotificationIntent::MarkRead, "Mod+Alt+U"),
        palette(NotificationIntent::MarkRead, strings::CMD_READ),
        chord(NotificationIntent::MarkAllRead, "Mod+Alt+A"),
        palette(NotificationIntent::MarkAllRead, strings::CMD_ALL),
        chord(NotificationIntent::Refresh, "Mod+R"),
        palette(NotificationIntent::Refresh, strings::CMD_REFRESH),
        palette(NotificationIntent::LoadMore, strings::CMD_MORE),
        palette(NotificationIntent::RetryMark, strings::CMD_RETRY_MARK),
        palette(NotificationIntent::RetryOpening, strings::CMD_RETRY_OPENING),
        chord(NotificationIntent::CloseOpening, "Escape"),
        palette(NotificationIntent::CloseOpening, strings::CMD_CLOSE_OPENING),
    ]
}

/// The access and push commands, for a host that draws the push controls.
#[must_use]
pub fn push_bindings() -> Vec<Binding<NotificationIntent>> {
    vec![
        palette(NotificationIntent::AskForAccess, strings::CMD_ASK),
        palette(NotificationIntent::AllowPush, strings::CMD_ALLOW_PUSH),
        palette(
            NotificationIntent::OpenPushSettings,
            strings::CMD_PUSH_SETTINGS,
        ),
        palette(NotificationIntent::RegisterPush, strings::CMD_REGISTER_PUSH),
        palette(NotificationIntent::RevokePush, strings::CMD_REVOKE_PUSH),
    ]
}
