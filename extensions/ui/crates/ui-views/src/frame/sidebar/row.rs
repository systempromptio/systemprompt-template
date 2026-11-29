//! One session row: indent by depth, an expander for a parent, the title, and
//! a running mark. Composed here rather than from the component row because
//! its title carries the shared-element id that flies to the session header.

use systemprompt_harness::client::screen::sidebar::SessionEntry;
use systemprompt_ui_components::button::ButtonSize;
use systemprompt_ui_components::feedback::Tone;
use systemprompt_ui_components::icon_button::{IconButtonKind, IconButtonProps};
use systemprompt_ui_components::indicators::StatusDot;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, Transition, row, text};

use super::super::motion::shared_title;
use super::super::size::SizeClass;
use super::super::{Dispatch, FrameIntent, strings};

pub(super) fn session<S: 'static>(
    t: &Tokens,
    entry: &SessionEntry,
    size: SizeClass,
    send: Dispatch<S>,
) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    let height = size.row_height(t);
    let title = entry.title.as_deref().unwrap_or(strings::UNTITLED);
    let id = entry.id.clone();
    let mut root = row()
        .key(format!("session-{}", entry.id.as_ref()))
        .role("option")
        .label(title)
        .description(if entry.busy { strings::RUNNING } else { "" })
        .focus_selected(entry.selected)
        .w_full()
        .min_h(height)
        .pl(s.sm + t.icons.md * f32::from(entry.depth))
        .pr(s.sm)
        .gap(s.xs)
        .center_y()
        .radius(k.radius.md)
        .motion(t.motion.control);
    if entry.selected {
        root = root.fill(t.colors.interaction_selected);
    }
    root = root.child(expander(t, entry, size, send));
    // Why: the title node changes key with the selection, so the one that
    // held the shared id leaves the tree as the header's title mounts with it,
    // which is what Rune needs to fly it.
    // Why: the title hugs its text so a flight moves the words, not a
    // stretched box; the open row's own title fades back in on the reflow
    // token as its copy flies away.
    let mut label = text(title.to_owned())
        .font(k.ty.ui)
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
            .matched_motion(t.motion.morph)
    };
    root = root.child(
        row()
            .key("title-slot")
            .grow(1.0)
            .shrink()
            .min_w(s.none)
            .child(label),
    );
    if entry.busy {
        root = root.child(
            StatusDot::new("running", Tone::Accent, strings::RUNNING)
                .pulse(true)
                .build(t)
                .a11y_hidden(),
        );
    }
    let root = k
        .interactive(root.focusable(true))
        .focus_ring(s.xxs, s.none, k.c.border_focus);
    root.on_press(move |state: &mut S| send(state, FrameIntent::SelectSession(id.clone())))
}

fn expander<S: 'static>(
    t: &Tokens,
    entry: &SessionEntry,
    size: SizeClass,
    send: Dispatch<S>,
) -> El {
    // Why: the expander and the space a childless row keeps for it are one
    // row height wide, so every title starts at the same edge.
    let side = size.row_height(t);
    let slot = row().key("expander-slot").w(side).min_w(side).center();
    if !entry.has_children {
        return slot.a11y_hidden();
    }
    let (glyph, label) = if entry.expanded {
        (t.kit.glyph.triangle_down, strings::HIDE_SUBTASKS)
    } else {
        (t.kit.glyph.triangle_right, strings::SHOW_SUBTASKS)
    };
    let id = entry.id.clone();
    let button = IconButtonProps::new("expander", glyph, label)
        .kind(IconButtonKind::Muted)
        .size(if size.is_compact() {
            ButtonSize::Medium
        } else {
            ButtonSize::Small
        })
        .expanded(entry.expanded)
        .view(t, move |state: &mut S| {
            send(state, FrameIntent::ToggleExpanded(id.clone()))
        });
    slot.child(button)
}
