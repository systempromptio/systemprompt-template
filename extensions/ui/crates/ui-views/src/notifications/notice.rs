//! One notification as grouped Compact content: what it says and when it
//! arrived on a card, then where opening it stands, for a host that pushes
//! a notice's own page.

use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::notice::{Callout, CalloutTone, InlineNotice};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, LiveRegion, col};
use systemprompt_ui_components::typography;
use systemprompt_ui_sections::row::RowRef;

use super::strings::{self, NoticeWords as W, word};
use super::toasts::body_of;
use super::{Dispatch, InboxModel, Notice, NotificationIntent, NotificationOpening, age};
use crate::governance::ago_in;

pub const NOTICE_CARD_KEY: &str = "notice-card";

fn card(t: &Tokens, notice: &Notice, (size, l): (SizeClass, Locale)) -> El {
    let sp = &t.layout.space;
    let when = W::Received.say(
        l,
        &[
            ("day", word(l, strings::day(notice.day))),
            ("when", &ago_in(l, age(notice.ago))),
        ],
    );
    col()
        .key(NOTICE_CARD_KEY)
        .role("article")
        .label(notice.title.clone())
        .w_full()
        .padding(sp.md)
        .gap(sp.sm)
        .fill(t.phone.grouped_card)
        .radius(t.kit.radius.md)
        .child(
            typography::item_title(t, size, notice.title.clone())
                .key("notice-title")
                .wrap(),
        )
        .child(
            typography::body(t, size, body_of(notice, l))
                .key("notice-body")
                .wrap(),
        )
        .child(typography::meta(t, size, when).key("notice-when"))
}

fn standing<S: 'static>(
    t: &Tokens,
    opening: &NotificationOpening,
    (size, l): (SizeClass, Locale),
    send: Dispatch<S>,
) -> El {
    let quiet = |key: &str, words: String| InlineNotice::new(key.to_owned(), words).size_class(size);
    match opening {
        NotificationOpening::Resolving => {
            quiet("opening-resolving", word(l, W::Opening).to_owned())
                .build(t)
                .busy(true)
        },
        NotificationOpening::Unknown => {
            quiet("opening-unknown", word(l, W::OpenUnknown).to_owned()).build(t)
        },
        NotificationOpening::Unavailable { destination } => quiet(
            "opening-unavailable",
            strings::open_unavailable(l, destination),
        )
        .build(t),
        NotificationOpening::Failed { cause } => Callout::new(
            "opening-failed",
            CalloutTone::Danger,
            word(l, W::OpenFailed),
            cause.clone(),
        )
        .size_class(size)
        .action(word(l, W::Retry), move |state: &mut S| {
            send(state, NotificationIntent::RetryOpening);
        })
        .build(t)
        .live_region(LiveRegion::Assertive),
    }
}

// Why: `model.opening` is the standing of the notice the section holds
// open; the host passes the row its page was pushed for.
pub fn notice_cards<S: 'static>(
    t: &Tokens,
    model: &InboxModel,
    row: &RowRef,
    size: SizeClass,
    send: Dispatch<S>,
) -> Vec<El> {
    let l = model.locale;
    let mut out: Vec<El> = model
        .notices
        .iter()
        .find(|notice| &notice.id == row)
        .map(|notice| card(t, notice, (size, l)))
        .into_iter()
        .collect();
    let unknown = out.is_empty().then_some(NotificationOpening::Unknown);
    if let Some(opening) = unknown.as_ref().or(model.opening.as_ref()) {
        out.push(standing(t, opening, (size, l), send));
    }
    out
}
