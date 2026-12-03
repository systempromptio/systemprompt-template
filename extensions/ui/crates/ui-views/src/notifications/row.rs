//! One inbox row in the kit's two-line list row anatomy: the unread dot in
//! the leading slot, the title over the body, the age as the trailing meta.
//! The row says unread in its label, so the dot is never the only sign. A
//! mark in flight draws the row read at once with a quiet "Saving" in place
//! of its age; a mark the instance refused draws it as it was, with "Not
//! saved", undoing what the press drew.

use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_components::reference::reference_row;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, el, row};
use systemprompt_ui_components::typography;

use super::strings::{self, NoticeWords as W, word};
use super::{Dispatch, Notice, NoticeMark, NotificationIntent, age};
use crate::governance::{ago_in, two_line_height};

fn copy(t: &Tokens, notice: &Notice, key: &str, (size, unread): (SizeClass, bool)) -> El {
    let s = &t.layout.space;
    let title = if unread {
        typography::body_strong(t, size, notice.title.clone())
    } else {
        typography::body(t, size, notice.title.clone())
    }
    .key(format!("{key}-title"))
    .truncate()
    .a11y_hidden();
    col()
        .key(format!("{key}-copy"))
        .grow(1.0)
        .shrink()
        .min_w(s.none)
        .gap(s.xxs)
        .child(title.shrink().min_w(s.none))
        .child(
            typography::meta(t, size, notice.body.clone())
                .key(format!("{key}-body"))
                .truncate()
                .a11y_hidden(),
        )
}

pub(super) fn notice_row<S: 'static>(
    t: &Tokens,
    notice: &Notice,
    mark: NoticeMark,
    (size, l): (SizeClass, Locale),
    send: Dispatch<S>,
) -> El {
    let k = &t.kit;
    // Why: a mark in flight is drawn done; a refused one shows the row as
    // the instance still holds it, which is the notice's own state.
    let unread = notice.unread && mark != NoticeMark::Marking;
    let s = &t.layout.space;
    let key = format!("notice-{}", notice.id.as_str());
    let id = notice.id.clone();
    // Why: a read row's dot is left unfilled, so it shows the surface under
    // it whether the inbox sits on content or on the pane's material.
    let marker = el()
        .key(format!("{key}-unread"))
        .size(s.xs, s.xs)
        .radius(t.layout.radius_full)
        .a11y_hidden();
    let marker = if unread {
        marker.fill(k.c.bg_accent)
    } else {
        marker
    };
    let copy = copy(t, notice, &key, (size, unread));
    let age = match mark {
        NoticeMark::Settled => ago_in(l, age(notice.ago)),
        NoticeMark::Marking => word(l, W::Marking).to_owned(),
        NoticeMark::Refused => word(l, W::MarkRefused).to_owned(),
    };
    let item = row()
        .key(key.clone())
        .role("button")
        .label(strings::row_label(l, &notice.title, unread))
        .description(format!("{}, {age}", notice.body))
        .focusable(true)
        .w_full()
        .min_h(two_line_height(t, size))
        .px(s.sm)
        .gap(s.sm)
        .center_y()
        .radius(t.layout.control_radius)
        .hover_fill(k.c.hover)
        .on_press(move |state: &mut S| send(state, NotificationIntent::Open(id.clone())))
        .child(
            col()
                .key(format!("{key}-lead"))
                .w(s.xs)
                .center()
                .child(marker),
        )
        .child(copy)
        .child(
            typography::meta(t, size, age)
                .key(format!("{key}-age"))
                .a11y_hidden(),
        );
    let item = k
        .interactive(item)
        .focus_ring(s.xxs, s.none, k.c.border_focus);
    let said = format!("{}\n{}", notice.title, notice.body);
    match reference_row(
        t,
        (&key, &said),
        size,
        (send, NotificationIntent::OpenReference),
    ) {
        Some(chips) => col()
            .key(format!("{key}-with-refs"))
            .w_full()
            .gap(s.xxs)
            .child(item)
            .child(chips.pl(s.sm + s.xs + s.sm)),
        None => item,
    }
}
