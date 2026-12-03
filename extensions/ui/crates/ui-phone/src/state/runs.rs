//! What a press on the runs list, the start form and the schedules does: a
//! filter choice, the forms pushed and filled, and the start, the
//! create and each schedule change queued for the client. A start, a create
//! and a fire are felt as a commit when sent; nothing is drawn as done until
//! the instance answers.

use systemprompt_identifiers::{ContextId, ScheduledJobId};
use systemprompt_ui_components::theme::rune::TextEdit;

use super::{Intent, PhoneState};
use crate::model::{RunScope, StartOutcome};
use crate::platform::HapticKind;
use crate::route::Screen;

fn typed(edit: &TextEdit) -> String {
    edit.text.trim().to_owned()
}

impl PhoneState {
    pub fn filter_runs(&mut self, scope: RunScope) {
        if self.runs.scope != scope {
            self.runs.scope = scope;
            self.send(Intent::FilterRuns(scope));
        }
    }

    // Why: pushes the start form; a draft backed out of earlier is kept.
    pub fn open_start(&mut self) {
        if self.start_draft.agent.is_none() {
            self.start_draft.agent = self.chat.agents.first().cloned();
        }
        self.routes.push(Screen::StartRun);
        self.send(Intent::Refresh(Screen::StartRun));
    }

    pub fn pick_start_agent(&mut self, agent: String) {
        self.start_draft.agent = Some(agent);
    }

    // Why: a repository typed without a branch checks out `main`, and a
    // start in flight is not sent again.
    pub fn start_run(&mut self) {
        if self.runs.start_blocked.is_some() || self.runs.starting {
            return;
        }
        let draft = &self.start_draft;
        let prompt = typed(&draft.prompt);
        let Some(agent) = draft.agent.clone().filter(|_| !prompt.is_empty()) else {
            return;
        };
        let address = typed(&draft.repository);
        let git_ref = match typed(&draft.git_ref) {
            branch if branch.is_empty() => "main".to_owned(),
            branch => branch,
        };
        let repository = (!address.is_empty()).then_some((address, git_ref));
        self.start_draft.asked = true;
        self.start_draft.address_fault = false;
        self.platform.haptic(HapticKind::Commit);
        self.send(Intent::StartRun {
            agent,
            prompt,
            repository,
        });
    }

    pub fn open_started(&mut self) {
        if let Some(StartOutcome::Started { run }) = self.runs.started.clone() {
            self.open_run(run);
        }
    }

    // Why: pushes the schedule form; a draft backed out of earlier is kept.
    pub fn open_schedule_form(&mut self) {
        if self.schedule_draft.agent.is_none() {
            self.schedule_draft.agent = self.chat.agents.first().cloned();
        }
        self.routes.push(Screen::NewSchedule);
        self.send(Intent::Refresh(Screen::NewSchedule));
    }

    pub fn pick_schedule_agent(&mut self, agent: String) {
        self.schedule_draft.agent = Some(agent);
    }

    // Why: every field is needed, and a create in flight is not sent again.
    pub fn create_schedule(&mut self) {
        if self.schedule_draft.sent || self.schedules.creating {
            return;
        }
        let draft = &self.schedule_draft;
        let (name, prompt, cron) = (typed(&draft.name), typed(&draft.prompt), typed(&draft.cron));
        let Some(agent) = draft.agent.clone() else {
            return;
        };
        if name.is_empty() || prompt.is_empty() || cron.is_empty() {
            return;
        }
        self.schedule_draft.sent = true;
        self.platform.haptic(HapticKind::Commit);
        self.send(Intent::CreateSchedule {
            name,
            agent,
            prompt,
            cron,
        });
    }

    fn idle_schedule(&self, id: &ScheduledJobId) -> bool {
        self.schedules.row(id).is_some_and(|row| !row.changing)
    }

    pub fn pause_schedule(&mut self, id: ScheduledJobId) {
        if self.idle_schedule(&id) {
            self.send(Intent::PauseSchedule(id));
        }
    }

    pub fn resume_schedule(&mut self, id: ScheduledJobId) {
        if self.idle_schedule(&id) {
            self.send(Intent::ResumeSchedule(id));
        }
    }

    pub fn run_schedule_now(&mut self, id: ScheduledJobId) {
        if self.idle_schedule(&id) {
            self.platform.haptic(HapticKind::Commit);
            self.send(Intent::RunScheduleNow(id));
        }
    }

    // Why: pushes one schedule's page over the list; the list's snapshot
    // already holds what it shows, so nothing is asked of the client.
    pub fn open_schedule(&mut self, id: ScheduledJobId) {
        self.routes.push(Screen::Schedule(id));
    }

    pub fn open_fired(&mut self, run: ContextId) {
        self.routes.reset(Screen::Runs);
        self.open_run(run);
    }
}
