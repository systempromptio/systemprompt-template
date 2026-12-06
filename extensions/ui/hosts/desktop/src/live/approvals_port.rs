//! The desktop as Approvals' host.
//!
//! The requests the open session waits on, as the docks hold them, are the
//! section's queue, and an answer the section sends is given through the docks,
//! so the request shows the same answer in flight wherever it is drawn.
//!
//! This window keeps no list of past decisions (the transcript records
//! each), so the queue's recent decisions are empty.

use systemprompt_ui_sections::approvals::model::{Lasting, WaitingApproval};
use systemprompt_ui_sections::approvals::{
    ApprovalsAnswer, ApprovalsAsked, ApprovalsCapability, ApprovalsPort, ApprovalsProblem,
    ApprovalsRequest, ApprovalsState, Queue, QueueStanding, Ticket, Verdict, answer,
};
use systemprompt_ui_views::components::locale::Elapsed;
use systemprompt_ui_views::docks::{DockIntent, DockRequest};
use systemprompt_ui_views::transcript::{PendingApproval, RowRef};

use super::LiveApp;

/// The section's state and, by call, the ticket of each answer on its way
/// to the engine.
#[derive(Debug, Clone)]
pub struct ApprovalsDesk {
    pub state: ApprovalsState,
    sent: Vec<(String, Ticket)>,
}

impl Default for ApprovalsDesk {
    fn default() -> Self {
        Self {
            state: ApprovalsState {
                lasting: Lasting::Always,
                ..ApprovalsState::default()
            },
            sent: Vec::new(),
        }
    }
}

// Why: the engine does not say when a request was asked, and one with no
// deadline never lapses.
fn waiting(held: &PendingApproval) -> WaitingApproval {
    WaitingApproval {
        call: RowRef(held.call.clone()),
        tool: held.request.title.clone(),
        summary: held.request.patterns.join(" "),
        agent: held.facts.agent.clone().unwrap_or_default(),
        asked: Elapsed::Now,
        lapses_in_ms: held.facts.lapses_in_ms.unwrap_or(i64::MAX),
        widening: None,
        rule: held.facts.rule.clone(),
        lasting_offered: true,
    }
}

fn refuse(app: &mut LiveApp, asked: ApprovalsAsked, problem: ApprovalsProblem) {
    answer(app, ApprovalsAnswer::Refused { asked, problem });
}

fn in_flight(app: &LiveApp, call: &str) -> bool {
    app.dock.approval(call).is_some_and(|a| a.phase.in_flight())
}

fn decide(app: &mut LiveApp, ticket: Ticket, call: RowRef, answer: (Verdict, Option<String>)) {
    let (verdict, feedback) = answer;
    let asked = ApprovalsAsked::Decide(ticket);
    if in_flight(app, &call.0) {
        return refuse(app, asked, ApprovalsProblem::Lapsed);
    }
    match verdict {
        Verdict::Once => super::intents::dock(app, DockIntent::Approve(call.clone())),
        Verdict::Deny => super::intents::dock(
            app,
            DockIntent::Deny {
                row: call.clone(),
                feedback,
            },
        ),
        Verdict::Lasting => {
            if !app.dock.apply(&DockIntent::Widen(call.clone())) {
                let capability = ApprovalsCapability::Lasting;
                return refuse(app, asked, ApprovalsProblem::Withheld { capability });
            }
            super::intents::dock(app, DockIntent::ConfirmWiden(call.clone()));
        },
    }
    if in_flight(app, &call.0) {
        app.approvals.sent.push((call.0, ticket));
    } else {
        refuse(app, asked, ApprovalsProblem::Lapsed);
    }
}

impl ApprovalsPort for LiveApp {
    fn approvals(&mut self) -> &mut ApprovalsState {
        &mut self.approvals.state
    }

    fn request(&mut self, request: ApprovalsRequest) {
        match request {
            ApprovalsRequest::Read => self.hear_approvals(),
            ApprovalsRequest::Watch | ApprovalsRequest::Detail(_) | ApprovalsRequest::Close => {},
            ApprovalsRequest::Decide {
                ticket,
                call,
                verdict,
                reason,
            } => decide(self, ticket, call, (verdict, reason)),
        }
    }
}

impl LiveApp {
    // Why: the section's queue is the docks' approvals, read again whenever
    // the docks change.
    pub(super) fn hear_approvals(&mut self) {
        let waiting = self
            .dock
            .requests()
            .iter()
            .filter_map(|request| match request {
                DockRequest::Approval(held) => Some(waiting(held)),
                _ => None,
            })
            .collect();
        self.approvals.state.locale = self.locale;
        let queue = Queue {
            waiting,
            recent: Vec::new(),
            standing: QueueStanding::Live,
        };
        answer(self, ApprovalsAnswer::Queue(Box::new(queue)));
    }

    // Why: the engine's word on an answer the section sent.
    pub(super) fn approval_replied(&mut self, call: &str, accepted: bool) {
        let Some(at) = self.approvals.sent.iter().position(|(c, _)| c == call) else {
            return self.hear_approvals();
        };
        let (_, ticket) = self.approvals.sent.remove(at);
        if accepted {
            answer(self, ApprovalsAnswer::Decided(ticket));
        } else {
            refuse(
                self,
                ApprovalsAsked::Decide(ticket),
                ApprovalsProblem::Lapsed,
            );
        }
    }
}
