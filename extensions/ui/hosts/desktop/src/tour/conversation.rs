//! The conversation group's scripts and the flows over it: a seed from
//! core's models, the frame view with the transcript and composer in it, a
//! viewport, and the intents and key presses that reach each state.

use systemprompt_ui_tour::{Press, Script, Step};

use super::{Scheme, Screen, TourState};
use crate::frame_app::{FrameApp, seed, seed_talk, talks, view};

const DESKTOP: (f32, f32) = (1120.0, 720.0);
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
const BACK: Step<FrameApp> = Step::Press(Press::BackTab);
const ENTER: Step<FrameApp> = Step::Press(Press::Enter);
const SPACE: Step<FrameApp> = Step::Press(Press::Space);

// Why: the server's side of an answer, which no key reaches: it confirms,
// and the request leaves the list.
fn confirm(app: &mut FrameApp) {
    let call = talks::approval_call(&app.talk.transcript);
    app.talk.transcript.confirm(&call);
}

// Why: a script has no wheel; the viewport reports the reader leaving the
// end as this, and the run then delivers more rows.
fn scroll_up(app: &mut FrameApp) {
    app.talk.transcript.set_following(false);
}

fn rows_arrive(app: &mut FrameApp) {
    app.talk.transcript.set_rows(talks::streamed_on().rows);
}

pub const READY: Script<FrameApp> = at(seed_talk::ready, DESKTOP, &[]);
pub const LOADING: Script<FrameApp> = at(seed_talk::loading, DESKTOP, &[]);
pub const STREAMING: Script<FrameApp> = at(seed_talk::streaming, DESKTOP, &[]);
// Why: a cold open lands at the end and follows it, so the reader leaves
// it first and the run delivers rows after.
pub const NEW_BELOW: Script<FrameApp> = at(
    seed_talk::streaming,
    DESKTOP,
    &[Step::Intent(scroll_up), Step::Intent(rows_arrive)],
);
pub const TOOL_OPEN: Script<FrameApp> = at(seed_talk::tool_open, DESKTOP, &[]);
pub const APPROVAL: Script<FrameApp> = at(seed_talk::approval, DESKTOP, &[]);
pub const APPROVING: Script<FrameApp> = at(seed_talk::approving, DESKTOP, &[]);
pub const CONFIRMED: Script<FrameApp> = at(seed_talk::approval_confirmed, DESKTOP, &[]);
pub const REFUSED: Script<FrameApp> = at(seed_talk::approval_refused, DESKTOP, &[]);
pub const POLICY: Script<FrameApp> = at(seed_talk::policy, DESKTOP, &[]);
pub const RULE: Script<FrameApp> = at(seed_talk::rule, DESKTOP, &[]);
pub const ERROR: Script<FrameApp> = at(seed_talk::error, DESKTOP, &[]);
pub const FAILED: Script<FrameApp> = at(seed_talk::failed, DESKTOP, &[]);
pub const SEND_FAILED: Script<FrameApp> = at(seed_talk::send_failed, DESKTOP, &[]);
pub const OFFLINE: Script<FrameApp> = at(seed_talk::offline, DESKTOP, &[]);
pub const PARTIAL: Script<FrameApp> = at(seed_talk::partial, DESKTOP, &[]);
pub const EMPTY: Script<FrameApp> = at(seed::project, DESKTOP, &[]);
pub const ATTACHMENTS: Script<FrameApp> = at(seed_talk::attachments, DESKTOP, &[]);
pub const COMPACTED: Script<FrameApp> = at(seed_talk::compacted, DESKTOP, &[]);
pub const REVERTED: Script<FrameApp> = at(seed_talk::reverted, DESKTOP, &[]);
pub const LONG: Script<FrameApp> = at(seed_talk::long, DESKTOP, &[]);
pub const MARKDOWN: Script<FrameApp> = at(seed_talk::markdown, DESKTOP, &[]);
pub const PLAN: Script<FrameApp> = at(seed_talk::plan, DESKTOP, &[]);
pub const LONG_PROMPT: Script<FrameApp> = at(seed_talk::long_prompt, NARROW, &[]);

// Why: each flow names its keys in order; the actions a person takes are
// the presses that act (Enter, Space, a typed key, a shortcut), and the
// flow tests hold them to the step budgets.
pub const FIRST_SEND: Script<FrameApp> = at(
    seed::keyboard,
    DESKTOP,
    &[
        BACK,
        BACK,
        BACK,
        BACK,
        BACK,
        BACK,
        Step::Press(Press::Char('H')),
        Step::Press(Press::Char('i')),
        ENTER,
    ],
);
pub const APPROVE_KEY: Script<FrameApp> = at(
    seed_talk::approval,
    DESKTOP,
    &[BACK, BACK, BACK, BACK, BACK, ENTER, Step::Intent(confirm)],
);
pub const DENY_KEY: Script<FrameApp> = at(
    seed_talk::approval,
    DESKTOP,
    &[
        BACK,
        BACK,
        BACK,
        BACK,
        BACK,
        BACK,
        ENTER,
        Step::Intent(confirm),
    ],
);
pub const TOOL_TOGGLE: Script<FrameApp> = at(
    seed_talk::ready,
    DESKTOP,
    &[BACK, BACK, BACK, BACK, BACK, SPACE, SPACE],
);
pub const SCROLL_RETURN: Script<FrameApp> = at(
    seed_talk::streaming,
    DESKTOP,
    &[
        Step::Intent(scroll_up),
        Step::Intent(rows_arrive),
        BACK,
        BACK,
        BACK,
        BACK,
        BACK,
        ENTER,
    ],
);
pub const NEW_SESSION_KEY: Script<FrameApp> = at(
    seed_talk::ready,
    DESKTOP,
    &[TAB, Step::Press(Press::Command('n'))],
);
pub const TAB_SESSION: Script<FrameApp> = at(seed_talk::ready, DESKTOP, &[]);
pub const INSPECTOR_RETURN: Script<FrameApp> = at(
    seed_talk::ready,
    DESKTOP,
    &[
        BACK,
        BACK,
        BACK,
        BACK,
        Step::Press(Press::Command('i')),
        Step::Press(Press::Escape),
    ],
);

// Why: the fields every conversation state shares; each registry entry
// names the rest and takes these with `..TALK`.
pub const TALK: TourState = TourState {
    id: "",
    row: None,
    group: "conversation",
    screen: "transcript",
    title: "",
    subject: "",
    purpose: "",
    schemes: &[Scheme::Light, Scheme::Dark],
    script: Screen::Frame(&READY),
};
