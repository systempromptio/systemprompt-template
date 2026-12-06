// Conversation's reducer under a recording port: every request the section
// hands its host is kept in order, and nothing is carried out.

mod answers;
mod naming;
mod sessions;
mod talk;
mod words;

use systemprompt_ui_components::locale::Elapsed;
use systemprompt_ui_sections::conversation::model::{
    AgentChoice, Day, Line, SessionKind, SessionRow, SessionStanding,
};
use systemprompt_ui_sections::conversation::sessions::SessionsHeard;
use systemprompt_ui_sections::conversation::transcript::{Transcript, TranscriptLoad};
use systemprompt_ui_sections::conversation::{
    ConversationAnswer, ConversationAsked, ConversationIntent, ConversationPort,
    ConversationProblem, ConversationRequest, ConversationState, Ticket, answer, dispatch,
};
use systemprompt_ui_sections::row::RowRef;

#[derive(Debug, Default)]
pub(crate) struct Fake {
    pub state: ConversationState,
    pub asked: Vec<ConversationRequest>,
    // A host that refuses every change from inside the request.
    pub refuses: Option<ConversationProblem>,
}

impl ConversationPort for Fake {
    fn conversation(&mut self) -> &mut ConversationState {
        &mut self.state
    }

    fn request(&mut self, request: ConversationRequest) {
        let ticket = ticket_of(&request);
        self.asked.push(request);
        if let Some((problem, ticket)) = self.refuses.clone().zip(ticket) {
            answer(
                self,
                ConversationAnswer::Refused {
                    asked: ConversationAsked::Change(ticket),
                    problem,
                },
            );
        }
    }
}

impl Fake {
    // A section whose first read answered with these sessions and one agent.
    pub(crate) fn read(rows: Vec<SessionRow>) -> Self {
        let mut fake = Self::default();
        fake.hear(ConversationAnswer::Sessions(Box::new(SessionsHeard {
            rows,
            archived: false,
            more: false,
        })));
        fake.hear(ConversationAnswer::Agents(vec![agent("builder")]));
        fake
    }

    pub(crate) fn press(&mut self, intent: ConversationIntent) -> Vec<ConversationRequest> {
        dispatch(self, intent);
        std::mem::take(&mut self.asked)
    }

    pub(crate) fn hear(&mut self, heard: ConversationAnswer) -> Vec<ConversationRequest> {
        answer(self, heard);
        std::mem::take(&mut self.asked)
    }

    pub(crate) fn titles(&self) -> Vec<&str> {
        self.state
            .sessions
            .rows
            .iter()
            .flatten()
            .map(|row| row.title.as_str())
            .collect()
    }
}

pub(crate) fn at(id: &str) -> RowRef {
    RowRef(id.to_owned())
}

pub(crate) fn agent(name: &str) -> AgentChoice {
    AgentChoice {
        name: name.to_owned(),
        description: String::new(),
    }
}

pub(crate) fn chat(id: &str, title: &str, day: Day) -> SessionRow {
    SessionRow {
        id: at(id),
        title: title.to_owned(),
        agent: "builder".to_owned(),
        kind: SessionKind::Chat,
        standing: SessionStanding::Idle,
        day,
        updated: Elapsed::Minutes(3),
    }
}

pub(crate) fn mine(text: &str) -> Line {
    Line::Mine {
        text: text.to_owned(),
        at: None,
    }
}

pub(crate) fn reply(text: &str, complete: bool) -> Line {
    Line::Reply {
        text: text.to_owned(),
        complete,
    }
}

// The conversation `id` as a host read it, with these lines.
pub(crate) fn transcript(id: &str, lines: Vec<Line>) -> Transcript {
    Transcript {
        conversation: Some(at(id)),
        agent: "builder".to_owned(),
        load: TranscriptLoad::Ready,
        lines,
        ..Transcript::default()
    }
}

// The ticket a change went out with.
pub(crate) fn ticket_of(request: &ConversationRequest) -> Option<Ticket> {
    match request {
        ConversationRequest::Change { ticket, .. } => Some(*ticket),
        _ => None,
    }
}
