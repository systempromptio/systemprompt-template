//! The frame's flows, over the desktop host's own state and view:
//!
//! the sidebar collapsing, the compact drawer opening and released after a
//! drag, the working pane opening at each size class (pushed at Compact,
//! floating over the conversation where it cannot dock, docked beside it at
//! Wide), and a side column resized.
//!
//! A width change is the only motion they may show; each is reversed part of
//! the way through.

use systemprompt_ui_desktop_tour::frame_app::{self, FrameApp, TourCell, apply, seed, view};
use systemprompt_ui_tour::cell::{COMPACT, WIDE};
use systemprompt_ui_views::components::theme::{Embedded, UiTheme};
use systemprompt_ui_views::frame::FrameIntent;
use systemprompt_ui_views::frame::work::{SIDEBAR_MAX, WorkIntent, sidebar_default};

use crate::flow::{Act, Flow, Reversible};

pub const DESKTOP: (f32, f32) = (1120.0, 720.0);
// Why: a Regular window too narrow to dock the pane beside the conversation,
// so the pane floats over it.
pub const OVERLAY: (f32, f32) = (760.0, 720.0);

// Why: a seed reads the cell it is drawn in; the audit names the reference
// brand at the flow's own width.
pub fn at(width: f32, seed: fn() -> FrameApp) -> FrameApp {
    let cell = TourCell {
        brand: Embedded::Systemprompt,
        width,
    };
    frame_app::with_cell(cell, seed)
}

fn desktop() -> FrameApp {
    at(DESKTOP.0, seed::project)
}

fn compact() -> FrameApp {
    at(COMPACT.0, seed::project)
}

fn opened_compact() -> FrameApp {
    at(COMPACT.0, seed::opened)
}

fn opened_overlay() -> FrameApp {
    at(OVERLAY.0, seed::opened)
}

fn opened_wide() -> FrameApp {
    at(WIDE.0, seed::opened)
}

fn work(s: &mut FrameApp, intent: WorkIntent) {
    apply(s, FrameIntent::Work(intent));
}

fn toggle_sidebar(s: &mut FrameApp) {
    work(s, WorkIntent::ToggleSidebar);
}

fn toggle_pane(s: &mut FrameApp) {
    work(s, WorkIntent::TogglePane);
}

// Why: the sidebar dragged out to its widest and back to its default, as a
// divider's release raises them.
fn widen_sidebar(s: &mut FrameApp) {
    work(s, WorkIntent::ResizeSidebar(SIDEBAR_MAX));
}

fn restore_sidebar(s: &mut FrameApp) {
    let t = UiTheme::embedded(Embedded::Systemprompt).tokens(false);
    work(s, WorkIntent::ResizeSidebar(sidebar_default(t)));
}

const fn open_drawer(s: &mut FrameApp) {
    s.drawer.open();
}

const fn close_drawer(s: &mut FrameApp) {
    s.drawer.close();
}

// Why: a drag past half the drawer and let go, where the frame's drag
// handler drives the drawer state.
fn drag_release(s: &mut FrameApp) {
    s.drawer.drag_to(0.6);
    s.drawer.release();
}

const fn flow(
    id: &'static str,
    purpose: &'static str,
    seed: fn() -> FrameApp,
    viewport: (f32, f32),
    transitions: &'static [Reversible<FrameApp>],
) -> Flow<FrameApp> {
    Flow {
        id,
        purpose,
        seed,
        view,
        viewport,
        acts: &[],
        transitions,
    }
}

pub static SIDEBAR_COLLAPSE: Flow<FrameApp> = Flow {
    acts: &[Act::Intent(toggle_sidebar), Act::Intent(toggle_sidebar)],
    ..flow(
        "frame-sidebar-collapse",
        "The sidebar collapses and opens again: a width change, no bounce",
        desktop,
        DESKTOP,
        &[Reversible {
            name: "sidebar-collapse",
            forward: toggle_sidebar,
            back: toggle_sidebar,
        }],
    )
};

pub static DRAWER: Flow<FrameApp> = Flow {
    acts: &[
        Act::Intent(open_drawer),
        Act::Intent(close_drawer),
        Act::Intent(drag_release),
    ],
    ..flow(
        "frame-drawer-compact",
        "At Compact the drawer opens, closes, and opens from a drag let go past half",
        compact,
        COMPACT,
        &[
            Reversible {
                name: "drawer-open",
                forward: open_drawer,
                back: close_drawer,
            },
            Reversible {
                name: "drawer-drag-release",
                forward: drag_release,
                back: close_drawer,
            },
        ],
    )
};

const PANE: &[Reversible<FrameApp>] = &[Reversible {
    name: "pane-open",
    forward: toggle_pane,
    back: toggle_pane,
}];

pub static PANE_COMPACT: Flow<FrameApp> = Flow {
    acts: &[Act::Intent(toggle_pane), Act::Intent(toggle_pane)],
    ..flow(
        "frame-inspector-compact",
        "At Compact the working pane replaces the conversation and closes, with no slide",
        opened_compact,
        COMPACT,
        PANE,
    )
};

pub static PANE_OVERLAY: Flow<FrameApp> = Flow {
    acts: &[Act::Intent(toggle_pane), Act::Intent(toggle_pane)],
    ..flow(
        "frame-pane-overlay",
        "Where it cannot dock the working pane floats over the conversation and closes again",
        opened_overlay,
        OVERLAY,
        PANE,
    )
};

pub static PANE_DOCKED: Flow<FrameApp> = Flow {
    acts: &[Act::Intent(toggle_pane), Act::Intent(toggle_pane)],
    ..flow(
        "frame-pane-docked",
        "At Wide the working pane docks beside the conversation: a width change",
        opened_wide,
        WIDE,
        PANE,
    )
};

pub static COLUMNS_RESIZE: Flow<FrameApp> = Flow {
    acts: &[Act::Intent(widen_sidebar), Act::Intent(restore_sidebar)],
    ..flow(
        "frame-columns-resize",
        "The sidebar's column widens and narrows again: a width change, no bounce",
        desktop,
        DESKTOP,
        &[Reversible {
            name: "sidebar-resize",
            forward: widen_sidebar,
            back: restore_sidebar,
        }],
    )
};
