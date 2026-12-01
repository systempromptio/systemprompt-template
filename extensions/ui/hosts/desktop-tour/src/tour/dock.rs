//! The scripts for what holds the composer's place: an approval at each
//! stage, the queue, a question, the notices and the review, and the flows
//! over them by key. Each held request stands where the composer was, last
//! in the Tab order, so Shift+Tab from the end reaches its region, whose
//! keys answer it.

use systemprompt_ui_tour::{Press, Script, Step};

use super::conversation::{BACK, DESKTOP, ENTER, TAB, at, confirm};
use crate::frame_app::{FrameApp, seed_dock, seed_talk};

const fn ch(c: char) -> Step<FrameApp> {
    Step::Press(Press::Char(c))
}

pub const WIDENING: Script<FrameApp> = at(seed_dock::widening, DESKTOP, &[]);
pub const REASON: Script<FrameApp> = at(seed_dock::reason, DESKTOP, &[]);
pub const QUEUE: Script<FrameApp> = at(seed_dock::queue, DESKTOP, &[]);
pub const EXPANDED: Script<FrameApp> = at(seed_dock::expanded, DESKTOP, &[]);
pub const QUESTION: Script<FrameApp> = at(seed_dock::question, DESKTOP, &[]);
pub const SIGN_IN: Script<FrameApp> = at(seed_dock::sign_in, DESKTOP, &[]);
pub const OFFLINE: Script<FrameApp> = at(seed_talk::offline, DESKTOP, &[]);
pub const OFFLINE_LOWERED: Script<FrameApp> = at(seed_dock::offline_lowered, DESKTOP, &[]);
pub const SEND_FAILED: Script<FrameApp> = at(seed_dock::send_failed_notice, DESKTOP, &[]);
pub const REVIEW: Script<FrameApp> = at(seed_dock::review, DESKTOP, &[]);

// Why: R opens the reason stage; two Tabs pass the expand toggle to the
// field, the reason is typed and Enter in the field denies with it.
pub const DENY_REASON: Script<FrameApp> = at(
    seed_talk::approval,
    DESKTOP,
    &[
        BACK,
        BACK,
        BACK,
        BACK,
        BACK,
        ch('r'),
        TAB,
        TAB,
        ch('N'),
        ch('o'),
        ch(' '),
        ch('s'),
        ch('e'),
        ch('c'),
        ch('r'),
        ch('e'),
        ch('t'),
        ch('s'),
        ENTER,
        Step::Intent(confirm),
    ],
);

// Why: Escape backs out of a stage or lowers a Compact sheet; with the
// request asking it never answers it, so the request is still held.
pub const ESCAPE_KEEPS: Script<FrameApp> = at(
    seed_talk::approval,
    DESKTOP,
    &[BACK, BACK, BACK, BACK, BACK, Step::Press(Press::Escape)],
);

// Why: the queue's region is reached past its three actions, the expand
// toggle and Previous and Next; ] twice and [ once leave the second held.
pub const QUEUE_STEP: Script<FrameApp> = at(
    seed_dock::queue,
    DESKTOP,
    &[
        BACK,
        BACK,
        BACK,
        BACK,
        BACK,
        BACK,
        BACK,
        ch(']'),
        ch(']'),
        ch('['),
    ],
);
