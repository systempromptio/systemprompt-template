//! What a press on the runs list and the start form does: a filter choice, the
//! form pushed and filled, and the start queued for the client.
//!
//! A start is felt as a commit when sent; nothing is drawn as done until the
//! instance answers.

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
            self.start_draft.agent = self.agent_names().into_iter().next();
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
}
