//! The intents that exist only on the phone's touch screens (the approvals
//! list and a request's card, the agents, a run's start and cancel, the
//! schedules), each with the touch control that raises it. Gate U6 reads
//! these rows for the phone's own intent enums: a person reaches them by
//! pressing the control, not by a key. A control is named by its key, or
//! by `parent/key` when its key is the component's own (a notice's
//! action); a key ending in `-` is the stem of one keyed per row.

use std::fmt::Debug;

use crate::approvals::ApprovalsIntent;
use crate::runs::{AgentsIntent, CancelIntent, SchedulesIntent, StartIntent};
use crate::transcript::RowRef;

use super::approvals::CardIntent;

/// One row: the intent's variant and the control that raises it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TouchReach {
    pub variant: String,
    pub control: &'static str,
}

// Why: the variant's name as Debug writes it, so one table holds rows of
// several intent enums.
fn touch<I: Debug>(intent: I, control: &'static str) -> TouchReach {
    let shown = format!("{intent:?}");
    let variant = shown
        .split(|c: char| !c.is_alphanumeric() && c != '_')
        .next()
        .unwrap_or_default()
        .to_owned();
    TouchReach { variant, control }
}

fn row() -> RowRef {
    RowRef(String::new())
}

#[must_use]
pub fn touch_reaches() -> Vec<TouchReach> {
    vec![
        touch(ApprovalsIntent::Open(row()), "approval-"),
        touch(ApprovalsIntent::Refresh, "approvals-retry"),
        touch(CardIntent::Approve(String::new()), "approve-"),
        touch(
            CardIntent::Deny {
                call: String::new(),
                feedback: None,
            },
            "deny-",
        ),
        touch(CardIntent::Widen(String::new()), "approval-always-"),
        touch(CardIntent::CancelWiden, "cancel-always-"),
        touch(CardIntent::ConfirmWiden(String::new()), "approve-always-"),
        touch(CardIntent::Refresh, "approval-retry"),
        touch(AgentsIntent::Choose(row()), "agent-"),
        touch(AgentsIntent::Refresh, "agents-retry"),
        touch(StartIntent::PickAgent(0), "start-agent-"),
        touch(StartIntent::Start, "start-run"),
        touch(StartIntent::OpenStarted, "start-started/action"),
        touch(CancelIntent::Keep, "cancel-keep"),
        touch(CancelIntent::Confirm, "cancel-confirm"),
        touch(SchedulesIntent::Refresh, "schedules-retry"),
        touch(SchedulesIntent::Pause(row()), "schedule-toggle-"),
        touch(SchedulesIntent::Resume(row()), "schedule-toggle-"),
        touch(SchedulesIntent::RunNow(row()), "schedule-run-"),
        touch(SchedulesIntent::OpenForm, "schedule-new"),
        touch(SchedulesIntent::CloseForm, "schedule-close"),
        touch(SchedulesIntent::PickAgent(0), "schedule-agent-"),
        touch(SchedulesIntent::Create, "schedule-create"),
    ]
}

#[cfg(test)]
#[path = "touch_tests.rs"]
mod tests;
