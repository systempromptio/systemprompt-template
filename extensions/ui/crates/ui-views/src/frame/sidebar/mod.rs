//! The sidebar: a heading with the new-session action over the project's
//! sessions grouped by day, or why there are none. Collapsing springs the
//! slot's width to nothing on the disclosure token while the contents keep
//! their open width, clipped and fading, so nothing inside reflows; once
//! closed the contents leave the tree, so nothing hidden stays focusable.

mod empty;
mod row;

use systemprompt_harness::client::screen::sidebar::{SidebarModel, SidebarRow};
use systemprompt_ui_components::icon_button::{IconButtonKind, IconButtonProps};
use systemprompt_ui_components::layout::SectionHeader;
use systemprompt_ui_components::scroll::ScrollArea;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col};
use systemprompt_ui_components::theme::rune_kit::glyphs;

use super::size::SizeClass;
use super::{Dispatch, FrameIntent, strings};

// Why: the sidebar's open width in rows of the theme's tall row height; the
// theme names no sidebar width yet, and 7 tall rows is the width the desktop
// shell draws today.
const OPEN_WIDTH_IN_ROWS: f32 = 7.0;

fn open_width(t: &Tokens) -> f32 {
    t.layout.row_tall * OPEN_WIDTH_IN_ROWS
}

pub fn sidebar<S: 'static>(
    t: &Tokens,
    model: &SidebarModel,
    open: bool,
    size: SizeClass,
    send: Dispatch<S>,
) -> El {
    let none = t.layout.space.none;
    let slot = col()
        .key("sidebar")
        .role("navigation")
        .label(strings::SIDEBAR)
        .expanded(open)
        .h_full()
        .fill(t.kit.c.layer_01)
        .motion(t.motion.disclosure)
        .clip_soft(none);
    let (slot, width) = match (open, size) {
        (false, _) => (slot.w(none).a11y_hidden(), open_width(t)),
        (true, SizeClass::Regular) => (slot.w(open_width(t)), open_width(t)),
        (true, SizeClass::Compact) => {
            return slot
                .w_full()
                .child(heading(t, size, send))
                .child(list(t, model, size, send));
        },
    };
    if !open {
        return slot;
    }
    // Why: pinned to the leading edge at the open width, the contents are
    // cut by the closing slot rather than squeezed by it.
    let body = col()
        .key("sidebar-body")
        .w(width)
        .h_full()
        .pin(Some(none), Some(none), None, Some(none))
        .opacity_motion(t.motion.disclosure)
        .child(heading(t, size, send))
        .child(list(t, model, size, send));
    slot.child(body)
}

fn heading<S: 'static>(t: &Tokens, size: SizeClass, send: Dispatch<S>) -> El {
    let hit = size.hit_target(t);
    let new = IconButtonProps::new("new-session", &glyphs::PLUS, strings::NEW_SESSION)
        .kind(IconButtonKind::Ghost)
        .view(t, move |state: &mut S| send(state, FrameIntent::NewSession))
        .min_w(hit)
        .min_h(hit);
    SectionHeader::new("sessions-heading", strings::SESSIONS)
        .level(2)
        .trailing(new)
        .build(t)
}

fn list<S: 'static>(t: &Tokens, model: &SidebarModel, size: SizeClass, send: Dispatch<S>) -> El {
    match model {
        SidebarModel::Empty(why) => empty::empty(t, *why, size, send),
        SidebarModel::Rows(rows) => ScrollArea::new("session-list")
            .label(strings::SESSION_LIST)
            .children(rows.iter().map(|entry| {
                match entry {
                    SidebarRow::Header(day) => {
                        SectionHeader::new(format!("day-{day:?}"), strings::day(*day))
                            .level(3)
                            .build(t)
                    },
                    SidebarRow::Session(session) => row::session(t, session, size, send),
                }
            }))
            .build(t),
    }
}
