//! The conversation group's scripts and the flows over it: a seed from
//! core's models, the frame view with the transcript and composer in it, a
//! viewport, and the intents and key presses that reach each state.

use systemprompt_ui_tour::{Press, Script, Step};

use super::{Scheme, Screen, TourState};
use crate::frame_app::{FrameApp, seed, seed_talk, talks, view};

pub(super) const DESKTOP: (f32, f32) = (1120.0, 720.0);
const NARROW: (f32, f32) = (640.0, 600.0);

pub(super) const fn at(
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

pub(super) const TAB: Step<FrameApp> = Step::Press(Press::Tab);
pub(super) const BACK: Step<FrameApp> = Step::Press(Press::BackTab);
pub(super) const ENTER: Step<FrameApp> = Step::Press(Press::Enter);
const SPACE: Step<FrameApp> = Step::Press(Press::Space);

// Why: the server's side of an answer, which no key reaches: it confirms,
// the request leaves the docks and its record joins the transcript.
pub(super) fn confirm(app: &mut FrameApp) {
    app.talk.confirm();
}

// Why: a script has no wheel; the viewport reports the reader leaving the
// end as this, and the run then delivers more rows.
const fn scroll_up(app: &mut FrameApp) {
    app.talk.transcript.set_following(false);
}

fn rows_arrive(app: &mut FrameApp) {
    app.talk.transcript.set_rows(talks::streamed_on().rows);
}

pub(super) const READY: Script<FrameApp> = at(seed_talk::ready, DESKTOP, &[]);
pub(super) const LOADING: Script<FrameApp> = at(seed_talk::loading, DESKTOP, &[]);
pub(super) const STREAMING: Script<FrameApp> = at(seed_talk::streaming, DESKTOP, &[]);
// Why: a cold open lands at the end and follows it, so the reader leaves
// it first and the run delivers rows after.
pub(super) const NEW_BELOW: Script<FrameApp> = at(
    seed_talk::streaming,
    DESKTOP,
    &[Step::Intent(scroll_up), Step::Intent(rows_arrive)],
);
pub(super) const TOOL_OPEN: Script<FrameApp> = at(seed_talk::tool_open, DESKTOP, &[]);
pub(super) const APPROVAL: Script<FrameApp> = at(seed_talk::approval, DESKTOP, &[]);
pub(super) const APPROVING: Script<FrameApp> = at(seed_talk::approving, DESKTOP, &[]);
pub(super) const CONFIRMED: Script<FrameApp> = at(seed_talk::approval_confirmed, DESKTOP, &[]);
pub(super) const REFUSED: Script<FrameApp> = at(seed_talk::approval_refused, DESKTOP, &[]);
pub(super) const POLICY: Script<FrameApp> = at(seed_talk::policy, DESKTOP, &[]);
pub(super) const RULE: Script<FrameApp> = at(seed_talk::rule, DESKTOP, &[]);
pub(super) const ERROR: Script<FrameApp> = at(seed_talk::error, DESKTOP, &[]);
pub(super) const FAILED: Script<FrameApp> = at(seed_talk::failed, DESKTOP, &[]);
pub(super) const SEND_FAILED: Script<FrameApp> = at(seed_talk::send_failed, DESKTOP, &[]);
pub(super) const OFFLINE: Script<FrameApp> = at(seed_talk::offline, DESKTOP, &[]);
pub(super) const PARTIAL: Script<FrameApp> = at(seed_talk::partial, DESKTOP, &[]);
pub(super) const EMPTY: Script<FrameApp> = at(seed::project, DESKTOP, &[]);
pub(super) const ATTACHMENTS: Script<FrameApp> = at(seed_talk::attachments, DESKTOP, &[]);
pub(super) const COMPACTED: Script<FrameApp> = at(seed_talk::compacted, DESKTOP, &[]);
pub(super) const REVERTED: Script<FrameApp> = at(seed_talk::reverted, DESKTOP, &[]);
pub(super) const LONG: Script<FrameApp> = at(seed_talk::long, DESKTOP, &[]);
pub(super) const MARKDOWN: Script<FrameApp> = at(seed_talk::markdown, DESKTOP, &[]);
pub(super) const PLAN: Script<FrameApp> = at(seed_talk::plan, DESKTOP, &[]);
pub(super) const LONG_PROMPT: Script<FrameApp> = at(seed_talk::long_prompt, NARROW, &[]);

// Why: each flow names its keys in order; the actions a person takes are
// the presses that act (Enter, Space, a typed key, a shortcut), and the
// flow tests hold them to the step budgets. The request stands where the
// composer was, last in the Tab order: five Shift+Tabs pass its three
// actions and its expand toggle to the region, whose keys answer it.
pub(super) const APPROVE_KEY: Script<FrameApp> = at(
    seed_talk::approval,
    DESKTOP,
    &[BACK, BACK, BACK, BACK, BACK, ENTER, Step::Intent(confirm)],
);
pub(super) const DENY_KEY: Script<FrameApp> = at(
    seed_talk::approval,
    DESKTOP,
    &[
        BACK,
        BACK,
        BACK,
        BACK,
        BACK,
        Step::Press(Press::Char('d')),
        Step::Intent(confirm),
    ],
);
pub(super) const TOOL_TOGGLE: Script<FrameApp> = at(
    seed_talk::ready,
    DESKTOP,
    &[BACK, BACK, BACK, BACK, BACK, SPACE, SPACE],
);
pub(super) const SCROLL_RETURN: Script<FrameApp> = at(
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
pub(super) const NEW_SESSION_KEY: Script<FrameApp> = at(
    seed_talk::ready,
    DESKTOP,
    &[TAB, Step::Press(Press::Command('n'))],
);
pub(super) const TAB_SESSION: Script<FrameApp> = at(seed_talk::ready, DESKTOP, &[]);

// Why: the fields every conversation state shares; each registry entry
// names the rest and takes these with `..TALK`.
pub(super) const TALK: TourState = TourState {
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
