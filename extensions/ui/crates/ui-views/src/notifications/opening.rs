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

use super::push::{LineAction, quiet_line};
use super::{Dispatch, NotificationIntent, NotificationOpening, strings};
use crate::governance::{Failure, failed, muted_line, touch_height};

pub const OPENING_KEY: &str = "inbox-opening";

#[expect(clippy::unnecessary_wraps, reason = "a hook signature")]
const fn back() -> Option<LineAction> {
    Some(LineAction {
        key: "opening-back",
        words: strings::BACK_TO_INBOX,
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
    let s = &t.layout.space;
    let body = match state {
        NotificationOpening::Resolving => {
            muted_line(t, "opening-resolving", strings::OPENING, size).busy(true)
        },
        NotificationOpening::Unknown => quiet_line(
            t,
            size,
            ("opening-unknown", strings::OPEN_UNKNOWN.to_owned()),
            back(),
            send,
        ),
        NotificationOpening::Unavailable { destination } => quiet_line(
            t,
            size,
            (
                "opening-unavailable",
                strings::open_unavailable(destination),
            ),
            back(),
            send,
        ),
        NotificationOpening::Failed { cause } => {
            let retry = ButtonProps::new("opening-retry", strings::RETRY)
                .kind(ButtonKind::Secondary)
                .size(ButtonSize::Small)
                .view(t, move |state: &mut S| {
                    send(state, NotificationIntent::RetryOpening);
                })
                .min_h(touch_height(t, size));
            failed(
                t,
                &Failure {
                    key: "opening-failed",
                    title: strings::OPEN_FAILED,
                    cause,
                },
                size,
                retry,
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
