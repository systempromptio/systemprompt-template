//! One session row: the title at the leaf inset (children one step in) in
//! the body weight, then at the trailing edge its mode, pending-approval and
//! failed chips, the running dot and, for a parent, the disclosure chevron.
//! Selection is one quiet fill and nothing else; nothing in the row moves.

use crate::frame::strings::FrameWords;
use std::f32::consts::FRAC_PI_2;
use systemprompt_ui_components::locale::{Catalogue, Locale};

use systemprompt_screens::sidebar::{RowNotice, SessionEntry};
use systemprompt_ui_components::chip::{Chip, ChipTone};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, Key, KeyEvent, el, icon, row, text};
use systemprompt_ui_components::typography::TextRole;

use super::super::{Dispatch, FrameIntent, SizeClass, hit_target, row_height, strings};
use crate::composer::INPUT_KEY;

// Why: the one edge every leaf title starts at, from the panel's edge; the
// space scale's small step (12 pt in the systemprompt brand).
pub(in super::super) const fn leaf_inset(t: &Tokens) -> f32 {
    t.layout.space.sm
}

fn frame(t: &Tokens, key: String, depth: u8, size: SizeClass) -> El {
    let s = &t.layout.space;
    row()
        .key(key)
        .w_full()
        .min_h(row_height(t, size))
        .pl(s.md.mul_add(f32::from(depth), leaf_inset(t) - s.xs))
        .pr(s.xxs)
        .gap(s.xs)
        .center_y()
        .radius(t.layout.control_radius)
}

// Why: the mode a session runs in and what it waits on are chips at its
// trailing edge, a failure in the danger tone; each shrinks before the title
// does not. A dot means one thing, running: small and in the muted icon ink
// in both schemes, quieter than the title, so it never reads as a second
// selection mark. It holds still: the open session's header carries the
// window's one running loop (section 4).
fn with_marks(
    t: &Tokens,
    root: El,
    entry: &SessionEntry,
    pending: u32,
    (size, locale): (SizeClass, Locale),
) -> El {
    let s = &t.layout.space;
    let mut root = root;
    if let Some(mode) = entry.mode {
        let words = strings::mode(mode.as_str());
        root = root.child(chip(t, "mode", words, ChipTone::Neutral, size));
    }
    if pending > 0 {
        root = root.child(
            chip(t, "pending", pending.to_string(), ChipTone::Warning, size)
                .help(strings::waiting_approvals(locale, pending)),
        );
    }
    if entry.notice == Some(RowNotice::Failed) {
        let words = FrameWords::Failed.text(locale).to_owned();
        root = root.child(chip(t, "row-failed", words, ChipTone::Danger, size));
    }
    if entry.busy {
        root = root.child(
            el().key("running")
                .role("status")
                .label(FrameWords::Running.text(locale))
                .size(s.xs, s.xs)
                .radius(t.layout.radius_full)
                .fill(t.kit.c.icon_muted),
        );
    }
    root
}

pub(super) fn session<S: 'static>(
    t: &Tokens,
    entry: &SessionEntry,
    pending: u32,
    (size, send): (SizeClass, Dispatch<S>),
    locale: Locale,
) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    let title = entry
        .title
        .as_deref()
        .unwrap_or_else(|| FrameWords::Untitled.text(locale));
    let mut root = frame(
        t,
        format!("session-{}", entry.id.as_ref()),
        entry.depth,
        size,
    )
    .role("option")
    .label(title)
    .description(describe(entry, pending, locale))
    .focus_selected(entry.selected);
    // Why: the one selection style (N5): the selection fill, which every
    // list in the app shares, and the title in the base ink where the rest
    // are muted, so it reads without colour alone. No rule, no mark.
    if entry.selected {
        root = root.fill(t.colors.interaction_selected);
    }
    let ink = if entry.selected {
        k.c.text_base
    } else {
        k.c.text_muted
    };
    let label = text(title.to_owned())
        .key("title")
        .font(TextRole::Body.style(t, size))
        .color(ink)
        .shrink()
        .min_w(s.none)
        .truncate()
        .help_when_truncated(title)
        .a11y_hidden();
    root = root.child(
        row()
            .key("title-slot")
            .grow(1.0)
            .shrink()
            .min_w(s.none)
            .child(label),
    );
    root = with_marks(t, root, entry, pending, (size, locale));
    if entry.has_children {
        root = root.child(expander(t, entry, size, send, locale));
    }
    let id = entry.id.clone();
    let keys = entry.clone();
    let root = k
        .interactive(root.focusable(true))
        .focus_ring(s.xxs, -s.xxs, k.c.border_focus)
        .on_key(move |state: &mut S, ev: &KeyEvent, _| disclose(state, ev, &keys, send));
    let compact = size.is_compact();
    root.on_press_tx(move |state: &mut S, tx| {
        send(state, FrameIntent::SelectSession(id.clone()));
        // Why: at Compact the drawer closes on a pick, and focus goes on to
        // the session's composer rather than back to the drawer's toggle.
        if compact {
            let ring = tx.focus_visible();
            tx.focus_when_shown(INPUT_KEY, ring);
        }
    })
}

fn chip(t: &Tokens, key: &str, words: String, tone: ChipTone, size: SizeClass) -> El {
    Chip::new(key.to_owned(), words)
        .tone(tone)
        .size_class(size)
        .build(t)
        .a11y_hidden()
        .shrink()
        .min_w(t.layout.space.none)
        .clip_soft(t.layout.space.none)
}

// Why: what the row's chips and dot say, read with its title.
fn describe(entry: &SessionEntry, pending: u32, locale: Locale) -> String {
    let mut parts: Vec<String> = Vec::new();
    if let Some(mode) = entry.mode {
        parts.push(strings::mode(mode.as_str()));
    }
    if entry.busy {
        parts.push(FrameWords::Running.text(locale).to_owned());
    }
    if pending > 0 {
        parts.push(strings::waiting_approvals(locale, pending));
    }
    if entry.notice == Some(RowNotice::Failed) {
        parts.push(FrameWords::Failed.text(locale).to_owned());
    }
    parts.join(", ")
}

// Why: Right opens a closed parent and Left closes an open one, as a tree
// view does; Up and Down are the list's focus group.
fn disclose<S>(state: &mut S, ev: &KeyEvent, entry: &SessionEntry, send: Dispatch<S>) -> bool {
    let wants = match ev.key {
        Key::Right => !entry.expanded,
        Key::Left => entry.expanded,
        _ => return false,
    };
    if entry.has_children && wants {
        send(state, FrameIntent::ToggleExpanded(entry.id.clone()));
        return true;
    }
    false
}

fn expander<S: 'static>(
    t: &Tokens,
    entry: &SessionEntry,
    size: SizeClass,
    send: Dispatch<S>,
    locale: Locale,
) -> El {
    let k = &t.kit;
    // Why: a 16 pt chevron in a target of the icon plus the space scale's
    // extra-small step (24 pt in the systemprompt brand), and the touch
    // target on a compact width.
    let extent = if size.is_compact() {
        hit_target(t, size)
    } else {
        t.icons.md + t.layout.space.xs
    };
    let label = if entry.expanded {
        FrameWords::HideSubtasks.text(locale)
    } else {
        FrameWords::ShowSubtasks.text(locale)
    };
    let turn = if entry.expanded { 0.0 } else { -FRAC_PI_2 };
    let id = entry.id.clone();
    let chevron = icon(k.glyph.chevron_down, t.icons.md)
        .color(k.c.icon_muted)
        .rotate(turn)
        .a11y_hidden();
    // Why: not a tab stop of its own: in the roving list Left and Right on
    // the row do what it does.
    let button = el()
        .key("expander")
        .role("button")
        .label(label)
        .expanded(entry.expanded)
        .size(extent, extent)
        .center()
        .radius(t.layout.control_radius)
        .child(chevron);
    k.interactive(button)
        .focusable(false)
        .on_press(move |state: &mut S| send(state, FrameIntent::ToggleExpanded(id.clone())))
}
