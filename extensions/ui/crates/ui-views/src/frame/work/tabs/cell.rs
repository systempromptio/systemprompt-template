//! One tab: the document's glyph, its truncated name and a close that
//! shows on hover and on the selected tab. A press selects it, a drag along
//! the strip moves it, and Alt with an arrow moves it one place.

use systemprompt_ui_components::drag_list::{DragState, landing};
use systemprompt_ui_components::icon_button::{IconButtonKind, IconButtonProps};
use systemprompt_ui_components::layout::edge;
use systemprompt_ui_components::locale::Catalogue;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{Drag, El, Key, KeyEvent, Phase, icon, row};
use systemprompt_ui_components::theme::rune_kit::glyphs;
use systemprompt_ui_components::{focus, typography};

use super::words::TabWords;
use super::{DocTab, DocTabKind, DocTabs, TabHost, TabIntent, needed, tab_width};
use crate::transcript::RowRef;

pub(super) struct TabPlace {
    pub index: usize,
    pub len: usize,
    pub size: SizeClass,
}

pub(super) fn cell<S: 'static>(
    t: &Tokens,
    tabs: &DocTabs,
    doc: &DocTab,
    (place, host): (TabPlace, TabHost<S>),
) -> El {
    let (k, s) = (&t.kit, &t.layout.space);
    let l = tabs.locale;
    let id = doc.id.as_str();
    let chosen = tabs.selected.as_ref() == Some(&doc.id);
    let send = host.send;
    let TabPlace { index, len, size } = place;
    let (pick, shut) = (RowRef(id.to_owned()), RowRef(id.to_owned()));
    let close = IconButtonProps::new(
        format!("doc-tab-close-{id}"),
        &glyphs::CLOSE,
        TabWords::Close.say(l, &[("name", doc.title.as_str())]),
    )
    .kind(IconButtonKind::Ghost)
    .view(t, move |st: &mut S| {
        send(st, TabIntent::Close(shut.clone()));
    })
    .group_opacity(if chosen { 1.0 } else { 0.0 }, 1.0);
    let name = if chosen {
        typography::body_strong(t, size, doc.title.clone())
    } else {
        typography::body(t, size, doc.title.clone())
    };
    let shape = match doc.kind {
        DocTabKind::Text => &glyphs::FILE_TEXT,
        DocTabKind::Sheet => &systemprompt_ui_components::glyphs::SHEET,
        DocTabKind::Deck => &systemprompt_ui_components::glyphs::DECK,
    };
    let glyph = icon(shape, t.icons.md)
        .color(if chosen {
            k.c.icon_base
        } else {
            k.c.icon_muted
        })
        .a11y_hidden();
    let bar = if chosen {
        k.c.bg_accent
    } else {
        k.c.border_base
    };
    let cell = row()
        .key(format!("doc-tab-{id}"))
        .role("tab")
        .label(doc.title.clone())
        .focus_selected(chosen)
        .focusable(true)
        .hover_group()
        .w(needed(t, &doc.title))
        .max_w(tab_width(t))
        .min_w(s.none)
        .shrink()
        .px(s.sm)
        .gap(s.xs)
        .center_y()
        .border_sides([s.none, s.none, focus::width(t), s.none], bar)
        .child(glyph)
        .child(name.truncate().grow(1.0).shrink().min_w(s.none))
        .child(close)
        .on_press(move |st: &mut S| send(st, TabIntent::Select(pick.clone())));
    let cell = movable(cell, (index, len, needed(t, &doc.title)), host);
    let cell = if chosen {
        cell.fill(t.material.surface)
    } else {
        k.interactive(cell)
    };
    focus::ring(t, cell)
}

// Why: a tab moves by dragging it along the strip, or by Alt and an arrow
// while it has focus; Escape puts a held tab back.
fn movable<S: 'static>(cell: El, (index, len, pitch): (usize, usize, f32), host: TabHost<S>) -> El {
    let (access, moved) = (host.drag, host.moved);
    cell.on_drag(move |st: &mut S, d: &mut Drag, _| {
        let drag: &mut DragState = access(st);
        match d.phase {
            Phase::Down => drag.hold(index),
            Phase::Up => {
                if let Some((from, to)) = drag.release() {
                    moved(st, from, to);
                }
            },
            Phase::Move => drag.hover(landing(index, d.dx, pitch, len)),
        }
    })
    .on_key(move |st: &mut S, ev: &KeyEvent, _| {
        if ev.key == Key::Escape && access(st).held().is_some() {
            access(st).cancel();
            return true;
        }
        let later = match &ev.key {
            Key::Left => false,
            Key::Right => true,
            _ => return false,
        };
        if !ev.mods.alt {
            return false;
        }
        let to = if later {
            (index + 1 < len).then_some(index + 1)
        } else {
            index.checked_sub(1)
        };
        if let Some(to) = to {
            moved(st, index, to);
        }
        true
    })
}

#[must_use]
pub(super) fn hairline(t: &Tokens, strip: El) -> El {
    let none = t.layout.space.none;
    strip.border_sides([none, none, edge(t), none], t.kit.c.border_base)
}
