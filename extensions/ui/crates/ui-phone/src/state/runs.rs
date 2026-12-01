//! What a press on the runs list, the start form and the schedules does: a
//! filter choice, the forms opened, closed and filled, and the start, the
//! create and each schedule change queued for the client. A start, a create
//! and a fire are felt as a commit when sent; nothing is drawn as done until
//! the instance answers.

use systemprompt_ui_components::theme::rune::TextEdit;

use super::{Intent, PhoneState};
use crate::model::{RunScope, ScheduleDraft, StartDraft, StartOutcome};
use crate::platform::HapticKind;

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

    pub fn open_start(&mut self) {
        self.start_draft = StartDraft {
            open: true,
            agent: self.chat.agents.first().cloned(),
            ..StartDraft::default()
        };
    }

    pub fn close_start(&mut self) {
        self.start_draft = StartDraft::default();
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
            self.start_draft = StartDraft::default();
            self.open_run(run);
        }
    }

    pub fn open_schedule_form(&mut self) {
        self.schedule_draft = ScheduleDraft {
            open: true,
            agent: self.chat.agents.first().cloned(),
            ..ScheduleDraft::default()
        };
    }

    pub fn close_schedule_form(&mut self) {
        self.schedule_draft = ScheduleDraft::default();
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

    fn idle_schedule(&self, id: &str) -> bool {
        self.schedules.row(id).is_some_and(|row| !row.changing)
    }

    pub fn pause_schedule(&mut self, id: String) {
        if self.idle_schedule(&id) {
            self.send(Intent::PauseSchedule(id));
        }
    }

    pub fn resume_schedule(&mut self, id: String) {
        if self.idle_schedule(&id) {
            self.send(Intent::ResumeSchedule(id));
        }
    }

    pub fn run_schedule_now(&mut self, id: String) {
        if self.idle_schedule(&id) {
            self.platform.haptic(HapticKind::Commit);
            self.send(Intent::RunScheduleNow(id));
        }
    }

    pub fn open_fired(&mut self, run: String) {
        self.routes.reset(crate::route::Screen::Runs);
        self.open_run(run);
    }
}
