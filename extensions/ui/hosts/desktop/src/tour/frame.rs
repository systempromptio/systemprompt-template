//! The frame group's scripts: a seed from core's screen models, the frame
//! view, a viewport, and the intents and key presses that reach the state.

use systemprompt_ui_tour::{Press, Script, Step};
use systemprompt_ui_views::frame::FrameIntent;

use crate::frame_app::{FrameApp, apply, seed, view};

// Why: a desktop window under the kit's wide breakpoint, so the regular cell
// is the regular size class; the window rows use the frames they restore to.
const DESKTOP: (f32, f32) = (1120.0, 720.0);
const SHORT_DISPLAY: (f32, f32) = (1024.0, 560.0);
const RESTORED: (f32, f32) = (960.0, 640.0);
const NARROW: (f32, f32) = (640.0, 600.0);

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

fn select_first(app: &mut FrameApp) {
    let id = app.id(0);
    apply(app, FrameIntent::SelectSession(id));
}

pub const EMPTY_PROJECT: Script<FrameApp> = at(seed::empty_project, DESKTOP, &[]);
pub const SESSIONS_LOADING: Script<FrameApp> = at(seed::sessions_loading, DESKTOP, &[]);
pub const NO_MATCHES: Script<FrameApp> = at(seed::no_matches, DESKTOP, &[]);
pub const COLLAPSED: Script<FrameApp> = at(seed::collapsed, DESKTOP, &[]);
pub const LONG_NAMES: Script<FrameApp> = at(seed::long_names, DESKTOP, &[]);
pub const OFF_DISPLAY: Script<FrameApp> = at(seed::opened, SHORT_DISPLAY, &[]);
pub const RESTORE_FRAME: Script<FrameApp> = at(seed::opened, RESTORED, &[]);
pub const SECOND_START: Script<FrameApp> = at(seed::opened, DESKTOP, &[Step::Press(Press::Tab)]);
pub const NESTED_HEADER: Script<FrameApp> = at(seed::nested_header, NARROW, &[]);
pub const HEADER_LOADING: Script<FrameApp> = at(seed::header_loading, DESKTOP, &[]);
pub const HEADER_MISSING: Script<FrameApp> = at(seed::header_missing, DESKTOP, &[]);
pub const HEADER_READY: Script<FrameApp> = at(seed::opened, DESKTOP, &[]);
pub const TITLEBAR: Script<FrameApp> = at(seed::project, DESKTOP, &[]);
pub const SYNCING: Script<FrameApp> = at(seed::syncing, DESKTOP, &[]);
pub const NO_PROJECT: Script<FrameApp> = at(seed::no_project, DESKTOP, &[]);
pub const SYNC_FAILED: Script<FrameApp> = at(seed::sync_failed, DESKTOP, &[]);
pub const SYNC_OFFLINE: Script<FrameApp> = at(seed::sync_offline, DESKTOP, &[]);
pub const SYNC_REFUSED: Script<FrameApp> = at(seed::sync_refused, DESKTOP, &[]);
pub const SELECT: Script<FrameApp> = at(seed::keyboard, DESKTOP, &[Step::Intent(select_first)]);
pub const TAB_ORDER: Script<FrameApp> = at(seed::keyboard, DESKTOP, &[]);
const SPACE: Step<FrameApp> = Step::Press(Press::Space);
pub const ROWS: Script<FrameApp> = at(seed::keyboard, DESKTOP, &[TAB, TAB, TAB, TAB, TAB, TAB]);
pub const SPACE_SELECTS: Script<FrameApp> = at(
    seed::keyboard,
    DESKTOP,
    &[TAB, TAB, TAB, TAB, TAB, TAB, SPACE],
);
pub const SWITCHER_OPEN: Script<FrameApp> = at(seed::keyboard, DESKTOP, &[TAB, TAB, SPACE]);
pub const SWITCHER_CLOSED: Script<FrameApp> = at(
    seed::keyboard,
    DESKTOP,
    &[TAB, TAB, SPACE, Step::Press(Press::Escape)],
);
pub const COLLAPSE_KEY: Script<FrameApp> = at(seed::keyboard, DESKTOP, &[TAB, SPACE]);
pub const EXPAND_AGAIN: Script<FrameApp> = at(seed::keyboard, DESKTOP, &[TAB, SPACE, SPACE]);
