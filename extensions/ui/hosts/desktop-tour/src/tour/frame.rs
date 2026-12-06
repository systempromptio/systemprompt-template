//! The frame group's scripts: a seed from core's screen models, the frame
//! view, a viewport, and the intents and key presses that reach the state.

use systemprompt_ui_tour::{Press, Script, Step};
use systemprompt_ui_views::frame::FrameIntent;

use super::{Scheme, Screen, TourState};
use crate::frame_app::{FrameApp, apply, seed, seed_list, seed_work, view};

// Why: a desktop window under the kit's wide breakpoint, so the regular cell
// is the regular size class; the window rows use the frames they restore to.
const DESKTOP: (f32, f32) = (1120.0, 720.0);
const SHORT_DISPLAY: (f32, f32) = (1024.0, 560.0);
const RESTORED: (f32, f32) = (960.0, 640.0);
const NARROW: (f32, f32) = (640.0, 600.0);
// Why: a Regular window too narrow to dock the pane beside the conversation,
// so the pane floats over it, as the walk's 800 by 700 window does.
const PANE_NARROW: (f32, f32) = (800.0, 700.0);

const fn at(
    seed: fn() -> FrameApp,
    regular: (f32, f32),
    steps: &'static [Step<FrameApp>],
) -> Script<FrameApp> {
    Script {
        seed,
        view,
        regular,
        steps,
    }
}

const TAB: Step<FrameApp> = Step::Press(Press::Tab);

// Why: a script has no pointer step, so the edge drag is driven where the
// frame's drag handler drives it: the drawer state, past half, then let go.
fn drag_in(app: &mut FrameApp) {
    app.drawer.drag_to(0.6);
}

fn release(app: &mut FrameApp) {
    app.drawer.release();
}

fn select_first(app: &mut FrameApp) {
    let id = app.id(0);
    apply(app, FrameIntent::SelectSession(id));
}

pub(super) const EMPTY_PROJECT: Script<FrameApp> = at(seed::empty_project, DESKTOP, &[]);
pub(super) const SESSIONS_LOADING: Script<FrameApp> = at(seed::sessions_loading, DESKTOP, &[]);
pub(super) const NO_MATCHES: Script<FrameApp> = at(seed::no_matches, DESKTOP, &[]);
pub(super) const COLLAPSED: Script<FrameApp> = at(seed::collapsed, DESKTOP, &[]);
pub(super) const LONG_NAMES: Script<FrameApp> = at(seed::long_names, DESKTOP, &[]);
pub(super) const OFF_DISPLAY: Script<FrameApp> = at(seed::opened, SHORT_DISPLAY, &[]);
pub(super) const RESTORE_FRAME: Script<FrameApp> = at(seed::opened, RESTORED, &[]);
pub(super) const SECOND_START: Script<FrameApp> =
    at(seed::opened, DESKTOP, &[Step::Press(Press::Tab)]);
pub(super) const NESTED_HEADER: Script<FrameApp> = at(seed::nested_header, NARROW, &[]);
pub(super) const HEADER_LOADING: Script<FrameApp> = at(seed::header_loading, DESKTOP, &[]);
pub(super) const HEADER_MISSING: Script<FrameApp> = at(seed::header_missing, DESKTOP, &[]);
pub(super) const HEADER_READY: Script<FrameApp> = at(seed::opened, DESKTOP, &[]);
pub(super) const TITLEBAR: Script<FrameApp> = at(seed::project, DESKTOP, &[]);
pub(super) const SYNCING: Script<FrameApp> = at(seed::syncing, DESKTOP, &[]);
pub(super) const NO_PROJECT: Script<FrameApp> = at(seed::no_project, DESKTOP, &[]);
pub(super) const SYNC_FAILED: Script<FrameApp> = at(seed::sync_failed, DESKTOP, &[]);
pub(super) const SYNC_OFFLINE: Script<FrameApp> = at(seed::sync_offline, DESKTOP, &[]);
pub(super) const SYNC_REFUSED: Script<FrameApp> = at(seed::sync_refused, DESKTOP, &[]);
pub(super) const SELECT: Script<FrameApp> =
    at(seed::keyboard, DESKTOP, &[Step::Intent(select_first)]);
pub(super) const TAB_ORDER: Script<FrameApp> = at(seed::keyboard, DESKTOP, &[]);
const SPACE: Step<FrameApp> = Step::Press(Press::Space);
const DOWN: Step<FrameApp> = Step::Press(Press::Down);
const ENTER: Step<FrameApp> = Step::Press(Press::Enter);
// Why: the Tab order is the bar left to right (sidebar toggle, project,
// palette), then the sidebar top to bottom (new session, search, then the
// session list as one stop), so the sixth Tab reaches the list.
// Why: the header row's lead, centre and trail stops (toggle, app menu,
// project, palette, status, pane toggle) come first, then New session, Home,
// the open session's tab and the draft, and the eleventh stop is the list.
pub(super) const ROWS: Script<FrameApp> = at(
    seed::keyboard_list,
    DESKTOP,
    &[
        TAB, TAB, TAB, TAB, TAB, TAB, TAB, TAB, TAB, TAB, TAB, DOWN, DOWN,
    ],
);
pub(super) const SPACE_SELECTS: Script<FrameApp> = at(
    seed::keyboard,
    DESKTOP,
    &[
        TAB, TAB, TAB, TAB, TAB, TAB, TAB, TAB, TAB, TAB, TAB, DOWN, DOWN, ENTER,
    ],
);
pub(super) const COLLAPSE_KEY: Script<FrameApp> = at(seed::keyboard, DESKTOP, &[TAB, TAB, SPACE]);
// Why: the title bar's toggle is the sidebar toggle in both states, so focus
// stays on it and a second Space opens the sidebar again.
pub(super) const EXPAND_AGAIN: Script<FrameApp> =
    at(seed::keyboard, DESKTOP, &[TAB, TAB, SPACE, SPACE]);
pub(super) const DRAWER_OPEN: Script<FrameApp> = at(seed::keyboard, DESKTOP, &[TAB, TAB, SPACE]);
pub(super) const DRAWER_CLOSED: Script<FrameApp> = at(
    seed::keyboard,
    DESKTOP,
    &[TAB, TAB, SPACE, Step::Press(Press::Escape)],
);
pub(super) const EDGE_DRAG: Script<FrameApp> = at(
    seed::project,
    DESKTOP,
    &[Step::Intent(drag_in), Step::Intent(release)],
);
pub(super) const THREE_COLUMNS: Script<FrameApp> = at(seed_work::three_columns, DESKTOP, &[]);
pub(super) const SIDEBAR_ONLY: Script<FrameApp> = at(seed_work::sidebar_only, DESKTOP, &[]);
pub(super) const PANE_ONLY: Script<FrameApp> = at(seed_work::pane_only, DESKTOP, &[]);
pub(super) const PANE_EMPTY: Script<FrameApp> = at(seed_work::pane_empty, DESKTOP, &[]);
pub(super) const PANE_OVERLAY: Script<FrameApp> = at(seed_work::document, PANE_NARROW, &[]);
pub(super) const PANE_PUSHED: Script<FrameApp> = at(seed_work::details, DESKTOP, &[]);
pub(super) const PROPOSALS: Script<FrameApp> = at(seed_work::document, DESKTOP, &[]);
pub(super) const SUBJECT_CHIP: Script<FrameApp> = at(seed_work::chip, DESKTOP, &[]);
pub(super) const ARTIFACT_TABLE: Script<FrameApp> = at(seed_work::artifact_table, DESKTOP, &[]);
pub(super) const ARTIFACT_CHART: Script<FrameApp> = at(seed_work::artifact_chart, DESKTOP, &[]);
pub(super) const ARTIFACT_LIST: Script<FrameApp> = at(seed_work::artifact_list, DESKTOP, &[]);
pub(super) const ARTIFACT_TEXT: Script<FrameApp> = at(seed_work::artifact_text, DESKTOP, &[]);
pub(super) const ARTIFACT_FORM: Script<FrameApp> = at(seed_work::artifact_form, DESKTOP, &[]);
pub(super) const COLLAPSED_READING: Script<FrameApp> = at(seed::collapsed_reading, DESKTOP, &[]);
pub(super) const HOME: Script<FrameApp> = at(seed::project, DESKTOP, &[]);
pub(super) const DESTINATIONS: Script<FrameApp> = at(seed::listed, DESKTOP, &[]);
// Why: the density bar names a 1280 by 800 window, a Wide one by core's
// classes, so its regular cell is drawn at that size.
pub(super) const DENSITY: Script<FrameApp> = at(seed_list::many, (1280.0, 800.0), &[]);

// Why: the fields every frame state shares; each registry entry names the
// rest and takes these with `..FRAME`.
pub(super) const FRAME: TourState = TourState {
    id: "",
    row: None,
    group: "frame",
    screen: "frame",
    title: "",
    subject: "",
    purpose: "",
    schemes: &[Scheme::Light, Scheme::Dark],
    script: Screen::Frame(&HOME),
};
