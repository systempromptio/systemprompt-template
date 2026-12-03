// The Brain's reducer under a recording port: every request the section
// hands its host is kept in order, and nothing is carried out.

mod answers;
mod intents;
mod writes;

use chrono::{DateTime, TimeZone, Utc};
use systemprompt_ui_sections::brain::{
    BrainAnswer, BrainIntent, BrainPort, BrainRequest, BrainState, FactAct, FactRead, FactRow,
    FactStatus, FactsRead, FieldLine, ProposalKind, ProposalRow, ProposalState, answer, dispatch,
};
use systemprompt_ui_sections::row::RowRef;

#[derive(Debug, Default)]
pub(crate) struct Fake {
    pub state: BrainState,
    pub asked: Vec<BrainRequest>,
}

impl BrainPort for Fake {
    fn brain(&mut self) -> &mut BrainState {
        &mut self.state
    }

    fn request(&mut self, request: BrainRequest) {
        self.asked.push(request);
    }
}

impl Fake {
    // A section whose first read answered with these facts.
    pub(crate) fn read(rows: Vec<FactRow>, more: bool) -> Self {
        let mut fake = Self::default();
        fake.hear(BrainAnswer::Facts(Box::new(facts(rows, more))));
        fake
    }

    // The three facts read, and the first of them open and read.
    pub(crate) fn opened() -> Self {
        let mut fake = Self::read(three(), false);
        fake.press(BrainIntent::Open(at("a")));
        fake.hear(BrainAnswer::Fact(Box::new(FactRead {
            row: fact("a", FactStatus::Candidate),
            timeline: Vec::new(),
        })));
        fake
    }

    pub(crate) fn press(&mut self, intent: BrainIntent) -> Vec<BrainRequest> {
        dispatch(self, intent);
        std::mem::take(&mut self.asked)
    }

    pub(crate) fn hear(&mut self, heard: BrainAnswer) -> Vec<BrainRequest> {
        answer(self, heard);
        std::mem::take(&mut self.asked)
    }

    pub(crate) fn listed(&self) -> Vec<String> {
        self.state
            .listed()
            .into_iter()
            .map(|fact| fact.id.0.clone())
            .collect()
    }
}

pub(crate) fn at(id: &str) -> RowRef {
    RowRef(id.to_owned())
}

pub(crate) fn noon() -> DateTime<Utc> {
    Utc.timestamp_opt(1_780_000_000, 0)
        .single()
        .unwrap_or_default()
}

pub(crate) fn fact(id: &str, status: FactStatus) -> FactRow {
    FactRow {
        id: at(id),
        statement: format!("Fact {id} holds"),
        kind: "decision".to_owned(),
        subject: format!("client:{id}"),
        origin: "Entered by Ada".to_owned(),
        status,
        pinned: false,
        observed: noon(),
        updated: noon(),
        fields: vec![FieldLine {
            name: "statement".to_owned(),
            value: format!("Fact {id} holds"),
        }],
        acts: vec![
            FactAct::Confirm,
            FactAct::Dispute,
            FactAct::Retract,
            FactAct::Pin,
        ],
    }
}

pub(crate) fn facts(rows: Vec<FactRow>, more: bool) -> FactsRead {
    FactsRead {
        rows,
        more,
        at: noon(),
    }
}

pub(crate) fn three() -> Vec<FactRow> {
    vec![
        fact("a", FactStatus::Candidate),
        fact("b", FactStatus::Confirmed),
        fact("c", FactStatus::Disputed),
    ]
}

pub(crate) fn proposal(id: &str, state: ProposalState) -> ProposalRow {
    ProposalRow {
        id: at(id),
        summary: format!("Merge the duplicates of {id}"),
        analysis: "duplicates".to_owned(),
        kind: ProposalKind::Facts,
        state,
        at: noon(),
    }
}
