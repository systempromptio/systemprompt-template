//! One notification opened by its id (a push, or a row of the feed), while
//! the library resolves where it leads: one quiet line while it resolves,
//! one line and the way back to the feed when the instance holds no such
//! notification or it leads to a destination this phone does not offer,
//! and the failure callout with a retry when it could not be resolved. Once
//! it leads somewhere the host opens that page in this one's place.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps, ButtonSize};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col};

use systemprompt_ui_components::locale::Locale;

use super::push::{LineAction, quiet_line};
use super::strings::{self, NoticeWords as W, word};
use super::{Dispatch, NotificationIntent, NotificationOpening};
use crate::governance::{Failure, failed_in, muted_line, touch_height};

pub const OPENING_KEY: &str = "inbox-opening";

#[expect(clippy::unnecessary_wraps, reason = "a hook signature")]
fn back(l: Locale) -> Option<LineAction> {
    Some(LineAction {
        key: "opening-back",
        words: word(l, W::BackToInbox),
        kind: ButtonKind::Secondary,
        intent: NotificationIntent::CloseOpening,
    })
}

pub fn opening<S: 'static>(
    t: &Tokens,
    state: &NotificationOpening,
    size: SizeClass,
    send: Dispatch<S>,
) -> El {
    opening_in(t, state, (size, Locale::En), send)
}

// Why: an opening is an enum with no field to carry the language, so the
// host hands it beside the state.
pub fn opening_in<S: 'static>(
    t: &Tokens,
    state: &NotificationOpening,
    (size, l): (SizeClass, Locale),
    send: Dispatch<S>,
) -> El {
    let s = &t.layout.space;
    let body = match state {
        NotificationOpening::Resolving => {
            muted_line(t, "opening-resolving", word(l, W::Opening), size).busy(true)
        },
        NotificationOpening::Unknown => quiet_line(
            t,
            size,
            ("opening-unknown", word(l, W::OpenUnknown).to_owned()),
            back(l),
            send,
        ),
        NotificationOpening::Unavailable { destination } => quiet_line(
            t,
            size,
            (
                "opening-unavailable",
                strings::open_unavailable(l, destination),
            ),
            back(l),
            send,
        ),
        NotificationOpening::Failed { cause } => {
            let retry = ButtonProps::new("opening-retry", word(l, W::Retry))
                .kind(ButtonKind::Secondary)
                .size(ButtonSize::Small)
                .view(t, move |state: &mut S| {
                    send(state, NotificationIntent::RetryOpening);
                })
                .min_h(touch_height(t, size));
            failed_in(
                t,
                &Failure {
                    key: "opening-failed",
                    title: word(l, W::OpenFailed),
                    cause,
                },
                size,
                retry,
                l,
            )
        },
    };
    col()
        .key(OPENING_KEY)
        .w_full()
        .min_w(s.none)
        .h_full()
        .py(s.lg)
        .child(crate::look::column("opening-column", body))
}
