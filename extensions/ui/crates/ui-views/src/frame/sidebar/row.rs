//! One session row: the title at the leaf inset (children one step in), the
//! pulsing running dot and, for a parent, the disclosure chevron at the
//! trailing edge. Composed here rather than from the component row because its
//! title carries the shared-element id that flies to the session header.

use std::f32::consts::FRAC_PI_2;

use systemprompt_harness::client::screen::sidebar::SessionEntry;
use systemprompt_ui_components::feedback::Tone;
use systemprompt_ui_components::indicators::StatusDot;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, Key, KeyEvent, Transition, el, icon, row, text};
use systemprompt_ui_components::typography::TextRole;

use super::super::motion::shared_title;
use super::super::{Dispatch, FrameIntent, SizeClass, hit_target, row_height, strings};
use crate::composer::INPUT_KEY;

// Why: the one edge every leaf title starts at, from the panel's edge; the
// space scale's small step (12 pt in the systemprompt brand).
pub(in super::super) fn leaf_inset(t: &Tokens) -> f32 {
    t.layout.space.sm
}

// Why: The box a session row and its skeleton share, so a skeleton swapped
// for the loaded row moves nothing.
pub(super) fn frame(t: &Tokens, key: String, depth: u8, size: SizeClass) -> El {
    let s = &t.layout.space;
    row()
        .key(key)
        .w_full()
        .min_h(row_height(t, size))
        .pl(leaf_inset(t) - s.xs + s.md * f32::from(depth))
        .pr(s.xxs)
        .gap(s.xs)
        .center_y()
        .radius(t.kit.radius.md)
}

pub(super) fn session<S: 'static>(
    t: &Tokens,
    entry: &SessionEntry,
    size: SizeClass,
    send: Dispatch<S>,
) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    let title = entry.title.as_deref().unwrap_or(strings::UNTITLED);
    let mut root = frame(
        t,
        format!("session-{}", entry.id.as_ref()),
        entry.depth,
        size,
    )
    .role("option")
    .label(title)
    .description(if entry.busy { strings::RUNNING } else { "" })
    .focus_selected(entry.selected)
    .motion(t.motion.control);
    if entry.selected {
        // Why: the selected row is the accent's selection tint (the accent at
        // low alpha over the panel, so it reads as a selection in both schemes
        // rather than as a solid warning block) with the accent rule at its
        // leading edge, so it reads without colour alone.
        root = root.fill(t.colors.interaction_selected).child(
            el().key("selected-rule")
                .w(t.icons.stroke)
                .pin(Some(s.none), Some(s.xs), None, Some(s.xs))
                .radius(t.layout.radius_full)
                .fill(k.c.border_active)
                .a11y_hidden(),
        );
    }
    // Why: the title node changes key with the selection, so the one that
    // held the shared id leaves the tree as the header's title mounts with it,
    // which is what Rune needs to fly it. It hugs its text so a flight moves
    // the words, not a stretched box; the open row's own title fades back in
    // on the reflow token as its copy flies away.
    let font = if entry.selected {
        TextRole::ItemTitle.style(t, size)
    } else {
        TextRole::Body.style(t, size)
    };
    let mut label = text(title.to_owned())
        .font(font)
        .color(k.c.text_base)
        .shrink()
        .min_w(s.none)
        .truncate()
        .a11y_hidden();
    label = if entry.selected {
        label
            .key("title-open")
            .transition(Transition::opacity())
            .transition_motion(t.motion.reflow, t.motion.reflow)
    } else {
        label
            .key("title")
            .matched(shared_title(&entry.id))
            .matched_motion(crate::signin::flight(t))
    };
    root = root.child(
        row()
            .key("title-slot")
            .grow(1.0)
            .shrink()
            .min_w(s.none)
            .child(label),
    );
    // Why: a running session shows the kit's status dot in the accent,
    // breathing on the pulse loop token, which Rune holds still under
    // reduced motion; the dot is a status labelled Running.
    if entry.busy {
        root = root.child(
            StatusDot::new("running", Tone::Info, strings::RUNNING)
                .pulse(true)
                .build(t),
        );
    }
    if entry.has_children {
        root = root.child(expander(t, entry, size, send));
    }
    let id = entry.id.clone();
    let keys = entry.clone();
    let root = k
        .interactive(root.focusable(true))
        .focus_ring(s.xxs, s.none, k.c.border_focus)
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
) -> El {
    let k = &t.kit;
    // Why: a 16 pt chevron in a target of the icon plus the space scale's
    // extra-small step (24 pt in the systemprompt brand), and the touch
    // target on a compact width.
    let side = if size.is_compact() {
        hit_target(t, size)
    } else {
        t.icons.md + t.layout.space.xs
    };
    let label = if entry.expanded {
        strings::HIDE_SUBTASKS
    } else {
        strings::SHOW_SUBTASKS
    };
    let turn = if entry.expanded { 0.0 } else { -FRAC_PI_2 };
    let id = entry.id.clone();
    let chevron = icon(k.glyph.chevron_down, t.icons.md)
        .color(k.c.icon_muted)
        .rotate(turn)
        .rotate_motion(t.motion.control)
        .a11y_hidden();
    // Why: not a tab stop of its own: in the roving list Left and Right on
    // the row do what it does.
    let button = el()
        .key("expander")
        .role("button")
        .label(label)
        .expanded(entry.expanded)
        .size(side, side)
        .center()
        .radius(k.radius.sm)
        .child(chevron);
    k.interactive(button)
        .focusable(false)
        .on_press(move |state: &mut S| send(state, FrameIntent::ToggleExpanded(id.clone())))
}
