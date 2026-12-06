// The Brain's scenes: the phone given what a read answered, then pressed
// as a person would, so each picture is a state the section reaches.

use systemprompt_ui_phone::{PhoneState, Screen};
use systemprompt_ui_sections::brain::{
    BrainAnswer, BrainAsked, BrainIntent, BrainProblem, BrainTab, FactAct, FactChange, FactRead,
    FactRow, FactStatus, FactsRead, FieldLine, Origin, ProposalKind, ProposalRow, ProposalState,
    TimelineLine, answer,
};
use systemprompt_ui_sections::row::RowRef;

use crate::support::{COMPACT, minutes_ago, now, signed_in};

const DAY: i64 = 24 * 60;

fn row(id: &str, about: (&str, &str), status: FactStatus, minutes: i64) -> FactRow {
    let live = status.is_live();
    FactRow {
        id: RowRef(id.to_owned()),
        statement: about.1.to_owned(),
        kind: "decision".to_owned(),
        subject: about.0.to_owned(),
        origin: if id == "f2" {
            Origin::Document
        } else {
            Origin::Entered
        },
        status,
        pinned: id == "f1",
        observed: minutes_ago(minutes + 30),
        updated: minutes_ago(minutes),
        fields: vec![
            FieldLine {
                name: "statement".to_owned(),
                value: about.1.to_owned(),
            },
            FieldLine {
                name: "owner".to_owned(),
                value: "Ada Lovelace".to_owned(),
            },
        ],
        acts: if live {
            let confirm = (status != FactStatus::Confirmed).then_some(FactAct::Confirm);
            let pin = if id == "f1" {
                FactAct::Unpin
            } else {
                FactAct::Pin
            };
            confirm
                .into_iter()
                .chain([FactAct::Dispute, FactAct::Retract, pin])
                .collect()
        } else {
            Vec::new()
        },
    }
}

pub(crate) fn heard(more: bool) -> FactsRead {
    FactsRead {
        rows: vec![
            row(
                "f1",
                ("client:acme", "Acme renews its contract every March."),
                FactStatus::Confirmed,
                6,
            ),
            row(
                "f2",
                ("project:atlas", "Atlas ships behind a feature flag."),
                FactStatus::Proposed,
                48,
            ),
            row(
                "f3",
                ("team:platform", "Platform owns the deploy pipeline."),
                FactStatus::Disputed,
                DAY + 20,
            ),
            row(
                "f4",
                ("client:globex", "Globex pays net 60."),
                FactStatus::Stale,
                3 * DAY,
            ),
            row(
                "f5",
                ("client:initech", "Initech is on the legacy plan."),
                FactStatus::Retired,
                9 * DAY,
            ),
        ],
        more,
        at: now(),
    }
}

fn proposal(id: &str, summary: &str, state: ProposalState, minutes: i64) -> ProposalRow {
    ProposalRow {
        id: RowRef(id.to_owned()),
        summary: summary.to_owned(),
        analysis: "duplicates".to_owned(),
        kind: ProposalKind::Facts,
        state,
        at: minutes_ago(minutes),
    }
}

pub(crate) fn proposals() -> Vec<ProposalRow> {
    vec![
        proposal(
            "p1",
            "Merge two facts about Acme's renewal",
            ProposalState::Open,
            15,
        ),
        proposal(
            "p2",
            "Retire three stale facts about Globex",
            ProposalState::Open,
            DAY,
        ),
        proposal(
            "p3",
            "Raise the weight of pinned facts",
            ProposalState::Approved,
            2 * DAY,
        ),
    ]
}

pub(crate) fn brain_loading() -> PhoneState {
    let (mut state, _) = signed_in(COMPACT);
    state.routes.reset(Screen::Brain);
    state
}

fn read(more: bool) -> PhoneState {
    let mut state = brain_loading();
    answer(&mut state, BrainAnswer::Facts(Box::new(heard(more))));
    answer(&mut state, BrainAnswer::Proposals(proposals()));
    state
}

pub(crate) fn brain() -> PhoneState {
    read(false)
}

pub(crate) fn brain_more() -> PhoneState {
    read(true)
}

pub(crate) fn brain_empty() -> PhoneState {
    let mut state = brain_loading();
    let none = FactsRead {
        rows: Vec::new(),
        more: false,
        at: now(),
    };
    answer(&mut state, BrainAnswer::Facts(Box::new(none)));
    answer(&mut state, BrainAnswer::Proposals(Vec::new()));
    state
}

fn refused(problem: BrainProblem) -> PhoneState {
    let mut state = brain_loading();
    answer(
        &mut state,
        BrainAnswer::Refused {
            asked: BrainAsked::Read,
            problem,
        },
    );
    state
}

pub(crate) fn brain_disabled() -> PhoneState {
    refused(BrainProblem::Disabled)
}

pub(crate) fn brain_failed() -> PhoneState {
    refused(BrainProblem::Unreachable)
}

pub(crate) fn brain_stale() -> PhoneState {
    let mut state = brain();
    answer(
        &mut state,
        BrainAnswer::Refused {
            asked: BrainAsked::Read,
            problem: BrainProblem::Unreachable,
        },
    );
    state
}

pub(crate) fn brain_filter() -> PhoneState {
    let mut state = brain();
    state.brain_intent(BrainIntent::ChooseFilter);
    state.brain_intent(BrainIntent::ToggleStatus(FactStatus::Confirmed));
    let mut narrowed = heard(false);
    narrowed.rows.truncate(1);
    answer(&mut state, BrainAnswer::Facts(Box::new(narrowed)));
    state.sent.clear();
    state
}

pub(crate) fn brain_review() -> PhoneState {
    let mut state = brain();
    state.brain_intent(BrainIntent::Tab(BrainTab::Review));
    state
}

pub(crate) fn brain_review_empty() -> PhoneState {
    let mut state = brain_empty();
    state.brain_intent(BrainIntent::Tab(BrainTab::Review));
    state
}

pub(crate) fn brain_fact() -> PhoneState {
    let mut state = brain();
    state.brain_intent(BrainIntent::Open(RowRef("f1".to_owned())));
    let line = |revision, change, minutes| TimelineLine {
        revision,
        change,
        actor: Some("Ada Lovelace".to_owned()),
        status: FactStatus::Confirmed,
        moved: None,
        at: minutes_ago(minutes),
    };
    let read = FactRead {
        row: heard(false).rows.remove(0),
        timeline: vec![
            line(3, FactChange::Pinned, 6),
            line(2, FactChange::Confirmed, DAY),
            line(1, FactChange::Created, 2 * DAY),
        ],
    };
    answer(&mut state, BrainAnswer::Fact(Box::new(read)));
    state.sent.clear();
    state
}

pub(crate) fn brain_fact_dispute() -> PhoneState {
    let mut state = brain_fact();
    state.brain_intent(BrainIntent::Act(FactAct::Dispute));
    state
}

pub(crate) fn brain_fact_edit() -> PhoneState {
    let mut state = brain_fact();
    state.brain_intent(BrainIntent::EditFields);
    state
}

pub(crate) fn brain_fact_erase() -> PhoneState {
    let mut state = brain_fact();
    state.brain_intent(BrainIntent::AskErase);
    state
}

pub(crate) fn brain_enter() -> PhoneState {
    let mut state = brain();
    state.brain_intent(BrainIntent::AddFact);
    state
}
