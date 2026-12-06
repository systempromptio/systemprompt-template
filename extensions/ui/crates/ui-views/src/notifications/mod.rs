//! Notifications: the inbox destination page (unread markers,
//!
//! rows grouped by day, each opening its subject at once) and the in-app toasts
//! for events that land while the app is open, through the kit's `ToastQueue`
//! in a polite live region. Views are pure: the section
//! (`systemprompt_ui_sections::notifications`) holds the state and moves it,
//! and its model and intent are re-exported here. [`inbox`] is the page with
//! its own heading; [`inbox_cards`] and [`notice_cards`] are the grouped
//! Compact content for a host whose chrome owns the title and the scroll.

mod bindings;
mod cards;
mod cards_push;
mod group_row;
mod inbox;
mod inbox_parts;
#[cfg(test)]
mod locale_tests;
mod notice;
mod opening;
mod page;
mod push;
mod row;
mod strings;
mod toasts;

use systemprompt_models::session::time::Ago;
use systemprompt_ui_components::locale::Elapsed;

pub use bindings::{
    notification_bindings, notification_bindings_in, push_bindings, push_bindings_in,
};
pub use cards::{INBOX_CARDS_KEY, inbox_cards};
pub use inbox::{INBOX_HEADING, INBOX_KEY, inbox, inbox_in};
pub use notice::{NOTICE_CARD_KEY, notice_cards};
pub use opening::{OPENING_KEY, opening, opening_in};
pub use page::notifications_page;
pub use strings::{NOT_STATED, closed, closed_in, summary_title};
pub use systemprompt_ui_sections::notifications::model::{
    FeedLoad, InboxModel, Notice, NoticeDay, NoticeMark, NotificationOpening, PushBanner, Subject,
};
pub use systemprompt_ui_sections::notifications::{
    Actor, ArrivalSummary, InboxEntry, InboxFilter, NoticeGroup, NoticeKind, NoticeSource,
    NotificationIntent, Provenance,
};
pub use toasts::{notice_toast_in, summary_toast_in, toasts, toasts_in};

/// How the inbox hands an intent to the host's state.
pub type Dispatch<S> = fn(&mut S, NotificationIntent);

const DAYS_PER_WEEK: u64 = 7;

// Why: the governance pages' age words, so the inbox reads as they do.
pub(crate) fn age(elapsed: Elapsed) -> Ago {
    let whole = |n: u64| u32::try_from(n).unwrap_or(u32::MAX);
    match elapsed {
        Elapsed::Now => Ago::JustNow,
        Elapsed::Minutes(n) => Ago::Minutes(whole(n)),
        Elapsed::Hours(n) => Ago::Hours(whole(n)),
        Elapsed::Days(n) => Ago::Days(whole(n)),
        Elapsed::Weeks(n) => Ago::Days(whole(n.saturating_mul(DAYS_PER_WEEK))),
    }
}
