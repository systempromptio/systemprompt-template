//! Every inbox intent on a key or in the command palette, in the table
//! shape the transcript's uses.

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
        chord(NotificationIntent::MarkRead, "Mod+Shift+U"),
        palette(NotificationIntent::MarkRead, strings::CMD_READ),
        chord(NotificationIntent::MarkAllRead, "Mod+Shift+R"),
        palette(NotificationIntent::MarkAllRead, strings::CMD_ALL),
        chord(NotificationIntent::Refresh, "Mod+R"),
        palette(NotificationIntent::Refresh, strings::CMD_REFRESH),
        palette(NotificationIntent::LoadMore, strings::CMD_MORE),
        palette(NotificationIntent::AskForAccess, strings::CMD_ASK),
    ]
}
