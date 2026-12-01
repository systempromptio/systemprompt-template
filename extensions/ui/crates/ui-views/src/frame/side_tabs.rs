//! Side tabs: the open sessions as a vertical strip at the window's leading
//! edge, the layout a person picks with `TabLayout::SideTabs`. The strip
//! sits on the window's material with no fill of its own and a hairline at
//! its trailing edge; Home and New session head it as icon-and-label rows,
//! and it folds to an icon rail. Its width is the one thing that moves, on
//! the layout spring; a hover is a colour change.

use systemprompt_screens::store::SessionId;
use systemprompt_ui_components::icon_button::{IconButtonKind, IconButtonProps};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, Icon, Key, KeyEvent, col, el, icon, row, text};
use systemprompt_ui_components::theme::rune_kit::{glyphs as kit_glyphs, shell};
use systemprompt_ui_components::typography::TextRole;
use systemprompt_ui_components::{glyphs, motion};

use super::badge::badge;
use super::session_menu::tab_menu;
use super::titlebar::control_size;
use super::{Dispatch, FrameIntent, SizeClass, TabEntry, TabStrip, row_height, strings, tip};
use crate::composer::INPUT_KEY;

// Why: the open strip takes the theme's panel width (the sidebar's), and
// the rail holds one row's glyph inside the strip's own inset.
const fn open_width(t: &Tokens) -> f32 {
    t.layout.sidebar_width
}

fn rail_width(t: &Tokens, size: SizeClass) -> f32 {
    size.rows(t).hit + t.layout.space.xs * 2.0
}

// Why: the same model the top strip takes, so a host draws either from one
// state; `open` is `LayoutPrefs::side_open`. The rows' session menus go to
// `layer`.
pub fn side_tabs<S: 'static>(
    t: &Tokens,
    strip: &TabStrip<'_, S>,
    open: bool,
    size: SizeClass,
    send: Dispatch<S>,
    layer: &mut Vec<El>,
) -> El {
    let s = &t.layout.space;
    let none = s.none;
    let width = if open {
        open_width(t)
    } else {
        rail_width(t, size)
    };
    let others = strip.tabs.len() > 1;
    let mut rows = Vec::with_capacity(strip.tabs.len());
    for entry in strip.tabs {
        let selected = strip.selected == Some(&entry.id) && !strip.home;
        let mut drawn = side_tab(t, entry, selected, open, size, send);
        if let Some(menu) = strip.session_menu {
            drawn = tab_menu(t, &entry.id, drawn, others, menu, send, layer);
        }
        rows.push(drawn);
    }
    let list = col()
        .key("side-tab-list")
        .role("tablist")
        .label(strings::TABS)
        .w_full()
        .gap(s.xxs)
        .focus_group()
        .children(rows);
    let body = col()
        .key("side-tabs-body")
        .w(width)
        .h_full()
        .px(s.xs)
        .py(s.xs)
        .gap(s.xxs)
        .child(toggle(t, open, size, send))
        .child(home(t, strip.home, open, size, send))
        .child(new_session(t, open, size, send))
        .child(list);
    // Why: Fluent's panel motion (section 4.1): the strip's width moves on
    // the layout spring and what it holds lands at once, cut by the slot.
    col()
        .key("side-tabs")
        .role("navigation")
        .label(strings::TABS)
        .expanded(open)
        .w(width)
        .h_full()
        .motion(t.motion.layout)
        .clip_soft(none)
        .border_sides([none, t.layout.hairline, none, none], t.kit.c.border_muted)
        .child(motion::still(body))
}

// Why: one row of the strip: its glyph, and its label while the strip is
// open; folded to the rail the label is the row's name and tooltip only.
fn nav_row(t: &Tokens, key: String, glyph: El, label: &str, open: bool, size: SizeClass) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    let base = row()
        .key(key)
        .label(label)
        .w_full()
        .min_h(row_height(t, size))
        .px(s.xs)
        .gap(s.xs)
        .center_y()
        .radius(t.layout.control_radius)
        .hover_group()
        .child(glyph);
    if !open {
        return base;
    }
    base.child(
        text(label.to_owned())
            .key("label")
            .font(TextRole::Body.style(t, size))
            .color(k.c.text_base)
            .grow(1.0)
            .shrink()
            .min_w(s.none)
            .truncate()
            .help_when_truncated(label)
            .a11y_hidden(),
    )
}

fn glyph(t: &Tokens, g: &'static Icon) -> El {
    icon(g, t.icons.md).color(t.kit.c.icon_muted).a11y_hidden()
}

fn toggle<S: 'static>(t: &Tokens, open: bool, size: SizeClass, send: Dispatch<S>) -> El {
    let label = if open {
        strings::HIDE_SIDEBAR
    } else {
        strings::SHOW_SIDEBAR
    };
    let button = IconButtonProps::new("side-tabs-toggle", &shell::SIDEBAR, label)
        .kind(IconButtonKind::Ghost)
        .size(control_size(size))
        .expanded(open)
        .view(t, move |state: &mut S| {
            send(state, FrameIntent::ToggleSidebar)
        });
    tip(button, label, &FrameIntent::ToggleSidebar)
}

fn home<S: 'static>(t: &Tokens, here: bool, open: bool, size: SizeClass, send: Dispatch<S>) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    let item = nav_row(
        t,
        "side-home".into(),
        glyph(t, &glyphs::GRID),
        strings::HOME,
        open,
        size,
    )
    .role("button")
    .expanded(here);
    let item = if here {
        item.fill(t.colors.interaction_selected)
    } else {
        item.hover_fill(k.c.hover)
    };
    let item = k
        .interactive(item.focusable(true))
        .focus_ring(s.xxs, -s.xxs, k.c.border_focus)
        .on_press(move |state: &mut S| send(state, FrameIntent::OpenHome));
    tip(item, strings::HOME, &FrameIntent::OpenHome)
}

fn new_session<S: 'static>(t: &Tokens, open: bool, size: SizeClass, send: Dispatch<S>) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    let plus = glyph(t, &kit_glyphs::PLUS);
    let item = nav_row(
        t,
        "side-new-session".into(),
        plus,
        strings::NEW_SESSION,
        open,
        size,
    )
    .role("button")
    .hover_fill(k.c.hover);
    let item = k
        .interactive(item.focusable(true))
        .focus_ring(s.xxs, -s.xxs, k.c.border_focus)
        .on_press_tx(move |state: &mut S, tx| {
            send(state, FrameIntent::NewSession);
            let ring = tx.focus_visible();
            tx.focus_when_shown(INPUT_KEY, ring);
        });
    tip(item, strings::NEW_SESSION, &FrameIntent::NewSession)
}

fn side_tab<S: 'static>(
    t: &Tokens,
    entry: &TabEntry,
    selected: bool,
    open: bool,
    size: SizeClass,
    send: Dispatch<S>,
) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    let id = entry.id.as_ref().to_owned();
    let title = entry.title.as_deref().unwrap_or(strings::UNTITLED);
    let mut root = nav_row(
        t,
        format!("side-tab-{id}"),
        badge(t, entry.project.as_deref(), size),
        title,
        open,
        size,
    )
    .role("tab")
    .focus_selected(selected);
    if entry.busy {
        root = root.description(strings::RUNNING);
    }
    root = if selected {
        root.fill(t.colors.interaction_selected)
    } else {
        root.hover_fill(k.c.hover)
    };
    if entry.busy {
        root = root.child(
            el().key("running")
                .size(s.xs, s.xs)
                .radius(t.layout.radius_full)
                .fill(k.c.icon_muted)
                .a11y_hidden(),
        );
    }
    if open {
        root = root.child(close(t, &entry.id, selected, send));
    }
    let pressed = entry.id.clone();
    let keyed = entry.id.clone();
    let root = k
        .interactive(root.focusable(true))
        .focus_ring(s.xxs, -s.xxs, k.c.border_focus)
        .on_key(move |state: &mut S, ev: &KeyEvent, _| {
            if matches!(ev.key, Key::Delete | Key::Backspace) {
                send(state, FrameIntent::CloseTab(keyed.clone()));
                return true;
            }
            false
        })
        .on_press(move |state: &mut S| send(state, FrameIntent::SelectTab(pressed.clone())));
    if open {
        root
    } else {
        tip(root, title, &FrameIntent::SelectTab(entry.id.clone()))
    }
}

// Why: as on a top tab, the close shows on the open row and under the
// pointer or focus, and is not a tab stop of its own.
fn close<S: 'static>(t: &Tokens, id: &SessionId, selected: bool, send: Dispatch<S>) -> El {
    let target = id.clone();
    let button = IconButtonProps::new(
        format!("side-tab-close-{}", id.as_ref()),
        &kit_glyphs::CLOSE,
        strings::CLOSE_TAB,
    )
    .kind(IconButtonKind::Ghost)
    .size(control_size(SizeClass::Regular))
    .view(t, move |state: &mut S| {
        send(state, FrameIntent::CloseTab(target.clone()))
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
