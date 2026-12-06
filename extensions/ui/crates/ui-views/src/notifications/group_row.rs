//! One group of the inbox: a burst of one actor's notices of one kind on
//! one day, drawn as a single row (the actor's initial, the sentence that
//! counts them, the source chip, the newest age and the unread count) that
//! opens to list its items by name, with Mark read for the group.

use systemprompt_ui_components::avatar::Avatar;
use systemprompt_ui_components::button::{ButtonKind, ButtonProps, ButtonSize};
use systemprompt_ui_components::chip::Chip;
use systemprompt_ui_components::feedback::Tone;
use systemprompt_ui_components::indicators::dot_ink;
use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, el, row};
use systemprompt_ui_components::{focus, typography};

use super::row::{divided, item_row, title_inset};
use super::strings::{self, NoticeWords as W, word};
use super::{Dispatch, InboxModel, NoticeGroup, NoticeMark, NotificationIntent, age};
use crate::governance::{ago_in, touch_height, two_line_height};

fn unread_in(group: &NoticeGroup, model: &InboxModel) -> u64 {
    let n = group
        .notices
        .iter()
        .filter(|n| n.unread && model.mark(&n.id) != NoticeMark::Marking)
        .count();
    u64::try_from(n).unwrap_or(u64::MAX)
}

fn lead(t: &Tokens, group: &NoticeGroup, key: &str, unread: bool) -> El {
    let s = &t.layout.space;
    let dot = el()
        .key(format!("{key}-unread"))
        .size(s.xs, s.xs)
        .ml(-s.xs)
        .self_start()
        .radius(t.layout.radius_full)
        .a11y_hidden();
    let dot = if unread {
        dot.fill(dot_ink(t, Tone::Accent))
    } else {
        dot
    };
    row()
        .key(format!("{key}-lead"))
        .center_y()
        .a11y_hidden()
        .child(
            row().key(format!("{key}-avatar")).child(
                Avatar::new(group.actor.key.clone(), group.actor.name.clone())
                    .side(t.icons.sm)
                    .build(t),
            ),
        )
        .child(dot)
}

fn title_line(
    t: &Tokens,
    key: &str,
    (title, source, when): (El, &'static str, &str),
    size: SizeClass,
) -> El {
    row()
        .key(format!("{key}-line"))
        .w_full()
        .gap(t.layout.space.sm)
        .items_end()
        .child(title)
        .child(
            Chip::new(format!("{key}-source"), source)
                .quiet(true)
                .build(t)
                .a11y_hidden(),
        )
        .child(
            typography::meta(t, size, when.to_owned())
                .key(format!("{key}-age"))
                .a11y_hidden(),
        )
}

fn header<S: 'static>(
    t: &Tokens,
    group: &NoticeGroup,
    (unread, open): (u64, bool),
    (size, l): (SizeClass, Locale),
    send: Dispatch<S>,
) -> El {
    let s = &t.layout.space;
    let key = format!("notice-group-{}", group.key);
    let sentence = strings::group_sentence(l, &group.actor, group.kind, group.count());
    let when = group
        .newest()
        .map(|n| ago_in(l, age(n.ago)))
        .unwrap_or_default();
    let title = if unread > 0 {
        typography::body_strong(t, size, sentence.clone())
    } else {
        typography::body(t, size, sentence.clone())
    }
    .key(format!("{key}-title"))
    .truncate()
    .grow(1.0)
    .shrink()
    .min_w(s.none)
    .a11y_hidden();
    let source = word(l, strings::source(group.source));
    let line = title_line(t, &key, (title, source, &when), size);
    let toggle = word(l, if open { W::Collapse } else { W::Expand });
    let meta = if unread > 0 {
        format!("{} · {toggle}", strings::counted(l, W::GroupUnread, unread))
    } else {
        toggle.to_owned()
    };
    let copy = col()
        .key(format!("{key}-copy"))
        .grow(1.0)
        .shrink()
        .min_w(s.none)
        .gap(s.xxs)
        .child(line)
        .child(
            typography::meta(t, size, meta.clone())
                .key(format!("{key}-meta"))
                .truncate()
                .a11y_hidden(),
        );
    let id = group.key.clone();
    let item = row()
        .key(key.clone())
        .role("button")
        .label(sentence)
        .description(format!("{source}, {when}, {meta}"))
        .expanded(open)
        .focusable(true)
        .grow(1.0)
        .shrink()
        .min_w(s.none)
        .min_h(two_line_height(t, size))
        .px(s.sm)
        .gap(s.sm)
        .center_y()
        .radius(t.layout.control_radius)
        .on_press(move |state: &mut S| send(state, NotificationIntent::ToggleGroup(id.clone())))
        .child(lead(t, group, &key, unread > 0))
        .child(copy);
    t.kit
        .interactive(item)
        .focus_ring(focus::width(t), s.none, focus::color(t))
}

pub(super) fn group_row<S: 'static>(
    t: &Tokens,
    group: &NoticeGroup,
    model: &InboxModel,
    size: SizeClass,
    send: Dispatch<S>,
) -> El {
    let (l, s) = (model.locale, &t.layout.space);
    let key = format!("notice-group-{}", group.key);
    let unread = unread_in(group, model);
    let open = model.expanded(&group.key);
    let mut top = row()
        .key(format!("{key}-row"))
        .w_full()
        .gap(s.sm)
        .center_y()
        .child(header(t, group, (unread, open), (size, l), send));
    if unread > 0 {
        let id = group.key.clone();
        top = top.child(
            ButtonProps::new(format!("{key}-mark"), word(l, W::MarkGroup).to_owned())
                .kind(ButtonKind::Ghost)
                .size(ButtonSize::Small)
                .view(t, move |state: &mut S| {
                    send(state, NotificationIntent::MarkGroupRead(id.clone()));
                })
                .min_h(touch_height(t, size)),
        );
    }
    let out = col()
        .key(format!("{key}-group"))
        .w_full()
        .gap(s.xxs)
        .child(top);
    if !open {
        return out;
    }
    let items = group
        .notices
        .iter()
        .map(|n| item_row(t, n, model.mark(&n.id), (size, l), send))
        .collect();
    out.child(
        col()
            .key(format!("{key}-items"))
            .role("list")
            .w_full()
            .pl(title_inset(t))
            .children(divided(t, &format!("{key}-items"), items)),
    )
}
