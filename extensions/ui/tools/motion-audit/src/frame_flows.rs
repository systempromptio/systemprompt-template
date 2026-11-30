//! The frame's flows, over the desktop host's own state and view: the
//! sidebar collapsing, the compact drawer opening and released after a drag,
//! and the inspector opening at each size class. A width change is the only
//! motion they may show; each is reversed part of the way through.

use systemprompt_ui_desktop::frame_app::{self, FrameApp, TourCell, apply, seed, view};
use systemprompt_ui_tour::cell::{COMPACT, WIDE};
use systemprompt_ui_views::components::theme::Embedded;
use systemprompt_ui_views::frame::FrameIntent;

use crate::flow::{Act, Flow, Reversible};

pub const DESKTOP: (f32, f32) = (1120.0, 720.0);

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

fn opened_desktop() -> FrameApp {
    at(DESKTOP.0, seed::opened)
}

fn opened_wide() -> FrameApp {
    at(WIDE.0, seed::opened)
}

fn toggle_sidebar(s: &mut FrameApp) {
    apply(s, FrameIntent::ToggleSidebar);
}

fn toggle_inspector(s: &mut FrameApp) {
    apply(s, FrameIntent::ToggleInspector);
}

fn open_drawer(s: &mut FrameApp) {
    s.drawer.open();
}

fn close_drawer(s: &mut FrameApp) {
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

const INSPECTOR: &[Reversible<FrameApp>] = &[Reversible {
    name: "inspector-open",
    forward: toggle_inspector,
    back: toggle_inspector,
}];

pub static INSPECTOR_COMPACT: Flow<FrameApp> = Flow {
    acts: &[Act::Intent(toggle_inspector), Act::Intent(toggle_inspector)],
    ..flow(
        "frame-inspector-compact",
        "At Compact the inspector replaces the session and closes, with no slide",
        opened_compact,
        COMPACT,
        INSPECTOR,
    )
};

pub static INSPECTOR_REGULAR: Flow<FrameApp> = Flow {
    acts: &[Act::Intent(toggle_inspector), Act::Intent(toggle_inspector)],
    ..flow(
        "frame-inspector-regular",
        "At Regular the inspector opens over the session and closes again",
        opened_desktop,
        DESKTOP,
        INSPECTOR,
    )
};

pub static INSPECTOR_WIDE: Flow<FrameApp> = Flow {
    acts: &[Act::Intent(toggle_inspector), Act::Intent(toggle_inspector)],
    ..flow(
        "frame-inspector-wide",
        "At Wide the inspector opens as a pane beside the session: a width change",
        opened_wide,
        WIDE,
        INSPECTOR,
    )
};
