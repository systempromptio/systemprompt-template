//! One open session's tab in the top strip: the project's letter, the
//! title, a running dot, and a close shown on the open tab and on hover.

use systemprompt_screens::store::SessionId;
use systemprompt_ui_components::icon_button::{IconButtonKind, IconButtonProps};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, Key, KeyEvent, el, row, text};
use systemprompt_ui_components::theme::rune_kit::glyphs as kit_glyphs;
use systemprompt_ui_components::typography::TextRole;

use super::badge::badge;
use super::titlebar::control_size;
use super::{Dispatch, FrameIntent, SizeClass, TabEntry, hit_target, strings, tip};

// Why: a tab's widest and narrowest, in the theme's rows: 240 pt holds a
// session's title, and at 96 pt the letter and the first word still show.
const TAB_MAX_ROWS: f32 = 7.5;
pub(super) const TAB_MIN_ROWS: f32 = 3.0;

pub(super) fn tab<S: 'static>(
    t: &Tokens,
    entry: &TabEntry,
    selected: bool,
    size: SizeClass,
    send: Dispatch<S>,
) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    let id = entry.id.as_ref().to_owned();
    let title = entry.title.as_deref().unwrap_or(strings::UNTITLED);
    let mut root = row()
        .key(format!("tab-{id}"))
        .role("tab")
        .label(title)
        .focus_selected(selected)
        .w(t.layout.row * TAB_MAX_ROWS)
        .shrink()
        .min_w(t.layout.row * TAB_MIN_ROWS)
        .min_h(hit_target(t, size))
        .pl(s.xs)
        .pr(s.xxs)
        .gap(s.xs)
        .center_y()
        .radius(t.layout.control_radius)
        .hover_group()
        .child(badge(t, entry.project.as_deref(), size))
        .child(
            text(title.to_owned())
                .key("tab-title")
                .font(TextRole::Body.style(t, size))
                .color(if selected {
                    k.c.text_base
                } else {
                    k.c.text_muted
                })
                .grow(1.0)
                .shrink()
                .min_w(s.none)
                .truncate()
                .help_when_truncated(title)
                .a11y_hidden(),
        );
    if entry.busy {
        root = root.description(strings::RUNNING);
    }
    root = if selected {
        root.fill(t.colors.interaction_selected)
    } else {
        root.hover_fill(k.c.hover)
    };
    // Why: a dot in a tab means one thing, running, in the muted icon ink;
    // it holds still (the open session's header carries the one loop).
    if entry.busy {
        root = root.child(
            el().key("running")
                .size(s.xs, s.xs)
                .radius(t.layout.radius_full)
                .fill(k.c.icon_muted)
                .a11y_hidden(),
        );
    }
    root = root.child(close(t, &entry.id, selected, send));
    let pressed = entry.id.clone();
    let keyed = entry.id.clone();
    k.interactive(root.focusable(true))
        .focus_ring(s.xxs, -s.xxs, k.c.border_focus)
        .on_key(move |state: &mut S, ev: &KeyEvent, _| {
            if matches!(ev.key, Key::Delete | Key::Backspace) {
                send(state, FrameIntent::CloseTab(keyed.clone()));
                return true;
            }
            false
        })
        .on_press(move |state: &mut S| send(state, FrameIntent::SelectTab(pressed.clone())))
}

// Why: the close shows on the open tab and while the pointer or focus is on
// a tab; it is not a tab stop of its own, since Delete on the tab and the
// close chord do what it does.
fn close<S: 'static>(t: &Tokens, id: &SessionId, selected: bool, send: Dispatch<S>) -> El {
    let target = id.clone();
    let button = IconButtonProps::new(
        format!("tab-close-{}", id.as_ref()),
        &kit_glyphs::CLOSE,
        strings::CLOSE_TAB,
    )
    .kind(IconButtonKind::Ghost)
    .size(control_size(SizeClass::Regular))
    .view(t, move |state: &mut S| {
        send(state, FrameIntent::CloseTab(target.clone()));
    })
    .focusable(false)
    .hover_alone();
    let button = if selected {
        button
    } else {
        button.group_opacity(0.0, 1.0)
    };
    tip(
        button,
        strings::CLOSE_TAB,
        &FrameIntent::CloseTab(id.clone()),
    )
}
