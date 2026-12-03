//! One approvals row in the kit's two-line list row anatomy: the tool over
//! its redacted subject, and the trailing meta (when a waiting request
//! lapses, how a recent one ended and when). A press opens the request.

use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, row};
use systemprompt_ui_components::typography;

use systemprompt_ui_components::locale::Locale;

use super::{ApprovalsIntent, Dispatch, RecentApproval, WaitingApproval, strings};
use crate::governance::{ago_in, two_line_height};
use crate::notifications::age;
use crate::transcript::RowRef;

// Why: what a row shows, read once from either kind of request.
struct Lines<'a> {
    key: String,
    call: &'a RowRef,
    title: &'a str,
    subject: &'a str,
    meta: String,
    label: String,
}

fn line<S: 'static>(t: &Tokens, lines: Lines<'_>, size: SizeClass, send: Dispatch<S>) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    let Lines {
        key,
        call,
        title,
        subject,
        meta,
        label,
    } = lines;
    let call = call.clone();
    let copy = col()
        .key(format!("{key}-copy"))
        .grow(1.0)
        .shrink()
        .min_w(s.none)
        .gap(s.xxs)
        .child(
            typography::body_strong(t, size, title.to_owned())
                .key(format!("{key}-title"))
                .truncate()
                .shrink()
                .min_w(s.none)
                .a11y_hidden(),
        )
        .child(
            typography::meta(t, size, subject.to_owned())
                .key(format!("{key}-subject"))
                .truncate()
                .a11y_hidden(),
        );
    let item = row()
        .key(key.clone())
        .role("button")
        .label(label)
        .description(format!("{subject}, {meta}"))
        .focusable(true)
        .w_full()
        .min_h(two_line_height(t, size))
        .px(s.sm)
        .gap(s.sm)
        .center_y()
        .radius(t.layout.control_radius)
        .hover_fill(k.c.hover)
        .on_press(move |state: &mut S| send(state, ApprovalsIntent::Open(call.clone())))
        .child(copy)
        .child(
            typography::meta(t, size, meta)
                .key(format!("{key}-meta"))
                .a11y_hidden(),
        );
    k.interactive(item)
        .focus_ring(s.xxs, s.none, k.c.border_focus)
}

pub(super) fn waiting_row<S: 'static>(
    t: &Tokens,
    request: &WaitingApproval,
    (size, l): (SizeClass, Locale),
    send: Dispatch<S>,
) -> El {
    let lines = Lines {
        key: format!("approval-{}", request.call.as_str()),
        call: &request.call,
        title: &request.tool,
        subject: &request.summary,
        meta: strings::lapses(l, request.lapses_in_ms),
        label: strings::waiting_label(l, &request.tool, &request.agent),
    };
    line(t, lines, size, send)
}

pub(super) fn recent_row<S: 'static>(
    t: &Tokens,
    decided: &RecentApproval,
    (size, l): (SizeClass, Locale),
    send: Dispatch<S>,
) -> El {
    let outcome = strings::ended(l, decided);
    let lines = Lines {
        key: format!("decided-{}", decided.call.as_str()),
        call: &decided.call,
        title: &decided.tool,
        subject: &decided.summary,
        meta: format!("{outcome}, {}", ago_in(l, age(decided.ago))),
        label: format!("{}, {outcome}", decided.tool),
    };
    line(t, lines, size, send)
}
