// Approvals' reducer under a recording port: every request the section
// hands its host is kept in order, and nothing is carried out.

mod answers;
mod intents;

use systemprompt_ui_components::locale::Elapsed;
use systemprompt_ui_sections::approvals::model::{
    Decision, RecentApproval, RecentOutcome, WaitingApproval, Widening,
};
use systemprompt_ui_sections::approvals::{
    ApprovalsAnswer, ApprovalsAsked, ApprovalsIntent, ApprovalsPort, ApprovalsProblem,
    ApprovalsRequest, ApprovalsState, Queue, QueueStanding, Ticket, answer, dispatch,
};
use systemprompt_ui_sections::row::RowRef;

#[derive(Debug, Default)]
pub(crate) struct Fake {
    pub state: ApprovalsState,
    pub asked: Vec<ApprovalsRequest>,
    // A host that refuses every answer from inside the request.
    pub refuses: Option<ApprovalsProblem>,
}

impl ApprovalsPort for Fake {
    fn approvals(&mut self) -> &mut ApprovalsState {
        &mut self.state
    }

    fn request(&mut self, request: ApprovalsRequest) {
        let ticket = ticket_of(&request);
        self.asked.push(request);
        if let Some((problem, ticket)) = self.refuses.clone().zip(ticket) {
            answer(
                self,
                ApprovalsAnswer::Refused {
                    asked: ApprovalsAsked::Decide(ticket),
                    problem,
                },
            );
        }
    }
}

impl Fake {
    // A section whose first read answered with these requests waiting.
    pub(crate) fn read(waiting: Vec<WaitingApproval>) -> Self {
        let mut fake = Self::default();
        fake.hear(ApprovalsAnswer::Queue(Box::new(queue(waiting, Vec::new()))));
        fake
    }

    pub(crate) fn press(&mut self, intent: ApprovalsIntent) -> Vec<ApprovalsRequest> {
        dispatch(self, intent);
        std::mem::take(&mut self.asked)
    }

    pub(crate) fn hear(&mut self, heard: ApprovalsAnswer) -> Vec<ApprovalsRequest> {
        answer(self, heard);
        std::mem::take(&mut self.asked)
    }
}

pub(crate) fn at(id: &str) -> RowRef {
    RowRef(id.to_owned())
}

pub(crate) fn waiting(id: &str) -> WaitingApproval {
    WaitingApproval {
        call: at(id),
        tool: "bash".to_owned(),
        summary: "cargo test".to_owned(),
        agent: "Builder".to_owned(),
        asked: Elapsed::Minutes(1),
        lapses_in_ms: 120_000,
        widening: None,
        rule: None,
        lasting_offered: true,
    }
}

pub(crate) fn widening(id: &str) -> WaitingApproval {
    WaitingApproval {
        widening: Some(Widening::Path {
            path: "/srv/data".to_owned(),
            write: true,
        }),
        ..waiting(id)
    }
}

pub(crate) fn decided(id: &str) -> RecentApproval {
    RecentApproval {
        call: at(id),
        tool: "bash".to_owned(),
        summary: "cargo test".to_owned(),
        outcome: RecentOutcome::Decided(Decision::Allowed),
        by: None,
        ago: Elapsed::Now,
    }
}

pub(crate) fn queue(waiting: Vec<WaitingApproval>, recent: Vec<RecentApproval>) -> Queue {
    Queue {
        waiting,
        recent,
        standing: QueueStanding::Live,
    }
}

// The ticket an answer went out with.
pub(crate) fn ticket_of(request: &ApprovalsRequest) -> Option<Ticket> {
    match request {
        ApprovalsRequest::Decide { ticket, .. } => Some(*ticket),
        _ => None,
    }
}
