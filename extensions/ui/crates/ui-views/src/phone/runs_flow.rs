//! What the Runs and Schedules destinations do beside drawing them: the
//! run the stack names is asked of the host once, each state the host
//! reports is put in the shell (the open run folded into its transcript),
//! a start refused for its address is said on the sheet, and every press
//! of the run, the start sheet, the cancel card and the schedules page
//! becomes an ask.

use std::time::SystemTime;

use systemprompt_mobile::{
    MobileError, RunDetailSnapshot, RunListSnapshot, RunSchedulesSnapshot, RunStart,
    ScheduleOutcome, SessionState,
};
use systemprompt_ui_components::theme::rune::TextEdit;

use super::chat::{Opening, opening_of};
use super::runs::{RunPage, RunsAsk, page_of, run_route};
use super::runs_model::{agent_names, refold};
use super::{HostAction, PhoneShell};
use crate::composer::SendPhase;
use crate::runs::{CancelIntent, SchedulesIntent, StartIntent};
use crate::transcript::RowRef;

pub(super) fn ask(shell: &mut PhoneShell, ask: RunsAsk) {
    shell.ask(HostAction::Runs(ask));
}

// Why: the run page nearest the top of the stack is the one held; its
// outputs page, pushed over it, keeps it.
fn wanted(shell: &PhoneShell) -> Option<String> {
    shell
        .stack
        .routes()
        .iter()
        .rev()
        .find_map(|route| match page_of(route) {
            Some(RunPage::Run(context) | RunPage::Outputs(context)) => Some(context),
            Some(RunPage::Start) | None => None,
        })
}

/// Run every frame: holds the run the stack names.
pub fn follow(shell: &mut PhoneShell) {
    let want = wanted(shell);
    if want == shell.runs.held {
        return;
    }
    if shell.runs.held.is_some() {
        ask(shell, RunsAsk::Release);
    }
    let runs = &mut shell.runs;
    runs.generation = runs.generation.wrapping_add(1);
    runs.held.clone_from(&want);
    runs.detail = None;
    runs.opening = Opening::Opening;
    runs.transcript = Default::default();
    runs.confirming_cancel = false;
    let generation = runs.generation;
    if let Some(context) = want {
        ask(
            shell,
            RunsAsk::Open {
                context,
                generation,
            },
        );
    }
}

pub fn receive_list(shell: &mut PhoneShell, snapshot: RunListSnapshot, now: SystemTime) {
    shell.runs.list = Some(snapshot);
    shell.runs.list_at = Some(now);
}

pub fn receive_detail(
    shell: &mut PhoneShell,
    generation: u64,
    snapshot: RunDetailSnapshot,
    now: SystemTime,
) {
    if generation != shell.runs.generation {
        return;
    }
    let runs = &mut shell.runs;
    let running = snapshot.summary.as_ref().is_some_and(|s| {
        matches!(
            s.state,
            SessionState::Running | SessionState::AwaitingApproval
        )
    });
    runs.steer.phase = if snapshot.cancelling {
        SendPhase::Stopping
    } else if running {
        SendPhase::Streaming
    } else {
        SendPhase::Idle
    };
    if !running && !snapshot.cancelling {
        runs.confirming_cancel = false;
    }
    runs.opening = Opening::Open;
    runs.detail = Some(snapshot);
    runs.detail_at = Some(now);
    refold(shell);
}

pub fn receive_schedules(shell: &mut PhoneShell, snapshot: RunSchedulesSnapshot, now: SystemTime) {
    let form = &mut shell.runs.form;
    let creating = snapshot.changing.iter().any(Option::is_none);
    let saved = matches!(snapshot.last_change, Some(ScheduleOutcome::Saved { .. }));
    if form.sent && !creating && saved {
        *form = super::runs::ScheduleDraft::default();
    } else if form.sent && !creating {
        form.sent = false;
    }
    shell.runs.schedules = Some(snapshot);
    shell.runs.schedules_at = Some(now);
}

/// The held run could not be opened.
pub fn open_failed(shell: &mut PhoneShell, generation: u64, error: &MobileError) {
    if generation == shell.runs.generation {
        shell.runs.opening = opening_of(error);
        refold(shell);
    }
}

/// A start the library refused before sending it: an address with a
/// credential in it is said on the sheet.
pub fn start_failed(shell: &mut PhoneShell, error: &MobileError) {
    shell.runs.start.asked = false;
    shell.runs.start.address_fault = matches!(error, MobileError::InvalidAddress);
}

fn text(edit: &TextEdit) -> String {
    edit.text.trim().to_owned()
}

pub(super) fn on_start(shell: &mut PhoneShell, intent: StartIntent) {
    match intent {
        StartIntent::PickAgent(i) => shell.runs.start.agent = Some(i),
        StartIntent::Start => {
            let draft = &shell.runs.start;
            let agent = draft
                .agent
                .and_then(|i| agent_names(shell).into_iter().nth(i));
            let prompt = text(&draft.prompt);
            let address = text(&draft.repository);
            let git_ref = match text(&draft.git_ref) {
                none if none.is_empty() => "main".to_owned(),
                named => named,
            };
            let Some(agent) = agent.filter(|_| !prompt.is_empty()) else {
                return;
            };
            let repository = (!address.is_empty()).then_some((address, git_ref));
            shell.runs.start.asked = true;
            shell.runs.start.address_fault = false;
            ask(
                shell,
                RunsAsk::Start {
                    agent,
                    prompt,
                    repository,
                },
            );
        },
        StartIntent::OpenStarted => {
            let started = shell.runs.list.as_ref().and_then(|l| match &l.started {
                Some(RunStart::Started { session }) => Some(session.context_id.as_str().to_owned()),
                _ => None,
            });
            if let Some(context) = started {
                shell.runs.start = super::runs::StartDraft::default();
                shell.stack.pop();
                shell.stack.push(run_route(&context));
            }
        },
    }
}

pub(super) fn on_cancel(shell: &mut PhoneShell, intent: CancelIntent) {
    match intent {
        CancelIntent::Keep => shell.runs.confirming_cancel = false,
        CancelIntent::Confirm => ask(shell, RunsAsk::Cancel),
    }
}

pub(super) fn on_schedules(shell: &mut PhoneShell, intent: SchedulesIntent) {
    let id = |row: RowRef| row.0;
    match intent {
        SchedulesIntent::Refresh => ask(shell, RunsAsk::RefreshSchedules),
        SchedulesIntent::Pause(row) => ask(shell, RunsAsk::Pause(id(row))),
        SchedulesIntent::Resume(row) => ask(shell, RunsAsk::Resume(id(row))),
        SchedulesIntent::RunNow(row) => ask(shell, RunsAsk::RunNow(id(row))),
        SchedulesIntent::OpenForm => shell.runs.form.open = true,
        SchedulesIntent::CloseForm => shell.runs.form = super::runs::ScheduleDraft::default(),
        SchedulesIntent::PickAgent(i) => shell.runs.form.agent = Some(i),
        SchedulesIntent::Create => {
            let form = &shell.runs.form;
            let agent = form
                .agent
                .and_then(|i| agent_names(shell).into_iter().nth(i));
            let (name, prompt, cron) = (text(&form.name), text(&form.prompt), text(&form.cron));
            let Some(agent) = agent else {
                return;
            };
            if name.is_empty() || prompt.is_empty() || cron.is_empty() {
                return;
            }
            shell.runs.form.sent = true;
            ask(
                shell,
                RunsAsk::CreateSchedule {
                    name,
                    agent,
                    prompt,
                    cron,
                },
            );
        },
    }
}
