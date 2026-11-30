//! One inbox row in the kit's two-line list row anatomy: the unread dot in
//! the leading slot, the title over the body, the age as the trailing meta.
//! The row says unread in its label, so the dot is never the only sign.

use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, el, row};
use systemprompt_ui_components::typography;

use super::{Dispatch, Notice, NotificationIntent, strings};
use crate::governance::{ago_words, two_line_height};

pub(super) fn notice_row<S: 'static>(
    t: &Tokens,
    notice: &Notice,
    size: SizeClass,
    send: Dispatch<S>,
) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    let key = format!("notice-{}", notice.id.as_str());
    let id = notice.id.clone();
    let marker = el()
        .key(format!("{key}-unread"))
        .size(s.xs, s.xs)
        .radius(t.layout.radius_full)
        .fill(if notice.unread {
            k.c.bg_accent
        } else {
            k.c.layer_01
        })
        .a11y_hidden();
    let title = if notice.unread {
        typography::body_strong(t, size, notice.title.clone())
    } else {
        typography::body(t, size, notice.title.clone())
    }
    .key(format!("{key}-title"))
    .truncate()
    .a11y_hidden();
    let copy = col()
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
        );
    let age = ago_words(notice.ago);
    let item = row()
        .key(key.clone())
        .role("button")
        .label(strings::row_label(&notice.title, notice.unread))
        .description(format!("{}, {age}", notice.body))
        .focusable(true)
        .w_full()
        .min_h(two_line_height(t, size))
        .px(s.sm)
        .py(s.xxs)
        .gap(s.sm)
        .center_y()
        .radius(k.radius.md)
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
    k.interactive(item)
        .focus_ring(s.xxs, s.none, k.c.border_focus)
}
