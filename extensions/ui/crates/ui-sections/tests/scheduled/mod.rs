// Scheduled's reducer under a recording port: every request the section
// hands its host is kept in order, and nothing is carried out.

mod answers;
mod list_intents;
mod panes;
mod row_intents;
mod words;

use systemprompt_ui_sections::row::RowRef;
use systemprompt_ui_sections::scheduled::model::{RoutinePlace, RoutineRow, RoutineState};
use systemprompt_ui_sections::scheduled::{
    ScheduledAnswer, ScheduledAsked, ScheduledIntent, ScheduledPort, ScheduledProblem,
    ScheduledRequest, ScheduledState, Ticket, answer, dispatch,
};

#[derive(Debug, Default)]
pub(crate) struct Fake {
    pub state: ScheduledState,
    pub asked: Vec<ScheduledRequest>,
    // A host that refuses every change from inside the request, as one that
    // cannot serve it does.
    pub refuses: Option<ScheduledProblem>,
}

impl ScheduledPort for Fake {
    fn scheduled(&mut self) -> &mut ScheduledState {
        &mut self.state
    }

    fn request(&mut self, request: ScheduledRequest) {
        let refusal = self.refuses.zip(ticket_of(&request));
        self.asked.push(request);
        if let Some((problem, ticket)) = refusal {
            answer(
                self,
                ScheduledAnswer::Refused {
                    asked: ScheduledAsked::Edit(ticket),
                    problem,
                },
            );
        }
    }
}

impl Fake {
    // A section whose first read answered with these routines.
    pub(crate) fn read(ids: &[&str]) -> Self {
        let mut fake = Self::default();
        fake.hear(ScheduledAnswer::Rows(
            ids.iter().map(|id| row(id)).collect(),
        ));
        fake
    }

    pub(crate) fn press(&mut self, intent: ScheduledIntent) -> Vec<ScheduledRequest> {
        dispatch(self, intent);
        std::mem::take(&mut self.asked)
    }

    pub(crate) fn hear(&mut self, heard: ScheduledAnswer) -> Vec<ScheduledRequest> {
        answer(self, heard);
        std::mem::take(&mut self.asked)
    }

    pub(crate) fn state_of(&self, id: &str) -> Option<RoutineState> {
        self.state
            .shown()
            .iter()
            .find(|r| r.id == at(id))
            .map(|r| r.state)
    }
}

pub(crate) fn at(id: &str) -> RowRef {
    RowRef(id.to_owned())
}

pub(crate) fn row(id: &str) -> RoutineRow {
    RoutineRow {
        id: at(id),
        name: format!("Task {id}"),
        owner: "This computer".to_owned(),
        mine: true,
        shared: false,
        place: RoutinePlace::Local,
        state: RoutineState::Active,
        schedule: None,
        last: None,
        next: None,
        failures: 0,
        unread: false,
        elsewhere: false,
    }
}

// The ticket a change went out with.
pub(crate) fn ticket_of(request: &ScheduledRequest) -> Option<Ticket> {
    match request {
        ScheduledRequest::SetEnabled { ticket, .. }
        | ScheduledRequest::Delete { ticket, .. }
        | ScheduledRequest::Duplicate { ticket, .. }
        | ScheduledRequest::MoveHere { ticket, .. }
        | ScheduledRequest::Save { ticket, .. }
        | ScheduledRequest::Grant { ticket, .. } => Some(*ticket),
        _ => None,
    }
}
