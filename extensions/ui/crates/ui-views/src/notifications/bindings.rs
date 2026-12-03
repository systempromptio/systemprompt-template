//! Every inbox intent on a key or in the command palette, in the table
//! shape the transcript's uses. Asking for access and the push controls are
//! a table of their own, `push_bindings`, which only a host that draws them
//! (a phone) lists, so the desktop's palette offers nothing that acts on
//! nothing.

use systemprompt_ui_components::locale::Locale;

use systemprompt_ui_components::reference::Reference;

use super::NotificationIntent;
use super::strings::{NoticeWords as W, word};
use crate::transcript::{Binding, IntoMake, Make, RowRef, chord, palette};

impl IntoMake<Self> for NotificationIntent {
    fn into_make(self) -> Make<Self> {
        Make::Plain(self)
    }
}

impl NotificationIntent {
    #[must_use]
    pub fn open_reference(row: RowRef) -> Self {
        Self::OpenReference(Reference::from_row(row.as_str()))
    }
}

#[must_use]
pub fn notification_bindings() -> Vec<Binding<NotificationIntent>> {
    notification_bindings_in(Locale::En)
}

#[must_use]
pub fn notification_bindings_in(locale: Locale) -> Vec<Binding<NotificationIntent>> {
    let say = |key: W| word(locale, key);
    vec![
        chord(NotificationIntent::Open, "Enter"),
        palette(NotificationIntent::Open, say(W::CmdOpen)),
        chord(NotificationIntent::MarkRead, "Mod+Alt+U"),
        palette(NotificationIntent::MarkRead, say(W::CmdRead)),
        chord(NotificationIntent::MarkAllRead, "Mod+Alt+A"),
        palette(NotificationIntent::MarkAllRead, say(W::CmdAll)),
        chord(NotificationIntent::Refresh, "Mod+R"),
        palette(NotificationIntent::Refresh, say(W::CmdRefresh)),
        palette(NotificationIntent::LoadMore, say(W::CmdMore)),
        palette(NotificationIntent::RetryMark, say(W::CmdRetryMark)),
        palette(NotificationIntent::RetryOpening, say(W::CmdRetryOpening)),
        chord(NotificationIntent::CloseOpening, "Escape"),
        palette(NotificationIntent::CloseOpening, say(W::BackToInbox)),
        palette(NotificationIntent::open_reference, say(W::CmdOpenReference)),
    ]
}

#[must_use]
pub fn push_bindings() -> Vec<Binding<NotificationIntent>> {
    push_bindings_in(Locale::En)
}

#[must_use]
pub fn push_bindings_in(locale: Locale) -> Vec<Binding<NotificationIntent>> {
    let say = |key: W| word(locale, key);
    vec![
        palette(NotificationIntent::AskForAccess, say(W::CmdAsk)),
        palette(NotificationIntent::AllowPush, say(W::CmdAllowPush)),
        palette(NotificationIntent::OpenPushSettings, say(W::CmdOsPush)),
        palette(NotificationIntent::RegisterPush, say(W::CmdRegisterPush)),
        palette(NotificationIntent::RevokePush, say(W::CmdRevokePush)),
    ]
}
