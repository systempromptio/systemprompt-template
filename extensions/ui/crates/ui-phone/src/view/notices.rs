//! The inbox on the grouped ground, drawn by the shared views from the
//! section's state: the feed as the root page, with its line about
//! notifications on this phone, and one notice pushed over it.

use systemprompt_ui_components::theme::rune::El;
use systemprompt_ui_sections::row::RowRef;
use systemprompt_ui_views::notifications::{inbox_cards, notice_cards};

use super::Ctx;
use super::states::grouped_page;
use crate::state::PhoneState;

pub(super) fn inbox(c: &Ctx<'_>, s: &PhoneState) -> El {
    let cards = inbox_cards(
        c.t,
        &s.notifications.inbox(),
        c.size,
        PhoneState::notice_intent,
    );
    grouped_page(c, s, "inbox-list", "Inbox", cards)
}

pub(super) fn notice(c: &Ctx<'_>, s: &PhoneState, id: &str) -> El {
    let cards = notice_cards(
        c.t,
        &s.notifications.inbox(),
        &RowRef(id.to_owned()),
        c.size,
        PhoneState::notice_intent,
    );
    grouped_page(c, s, "notice-detail", "Notification", cards)
}
