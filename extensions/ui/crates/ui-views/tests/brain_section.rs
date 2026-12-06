// The Brain section drawn at Compact: its words in every language, the
// facts as grouped rows with their status, one fact with what may be done
// to it, the proposals with their decisions, and a brain that is off as its
// reason with nothing to press.

use chrono::{DateTime, TimeZone, Utc};
use systemprompt_ui_sections::brain::{
    BrainAnswer, BrainAsked, BrainIntent, BrainPort, BrainProblem, BrainRequest, BrainState,
    BrainTab, FactAct, FactRead, FactRow, FactStatus, FactsRead, FieldLine, Origin, ProposalKind,
    ProposalRow, ProposalState, answer, dispatch,
};
use systemprompt_ui_views::brain::compact::{BrainCards, Section, brain_cards, fact_cards};
use systemprompt_ui_views::components::locale::parity::assert_parity;
use systemprompt_ui_views::components::theme::rune::{Cx, El, col};
use systemprompt_ui_views::frame::SizeClass;
use systemprompt_ui_views::transcript::RowRef;

use crate::views_support::{BRAND, COMPACT, assert_labelled, assert_touch, has, run, tokens};

#[derive(Default)]
struct Host {
    state: BrainState,
    fact: bool,
    dark: bool,
}

impl BrainPort for Host {
    fn brain(&mut self) -> &mut BrainState {
        &mut self.state
    }

    fn request(&mut self, _: BrainRequest) {}
}

fn noon() -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 11, 30, 12, 0, 0)
        .single()
        .expect("a valid instant")
}

fn fact(id: &str, status: FactStatus) -> FactRow {
    FactRow {
        id: RowRef(id.to_owned()),
        statement: format!("Fact {id} holds"),
        kind: "decision".to_owned(),
        subject: format!("client:{id}"),
        origin: Origin::Entered,
        status,
        pinned: false,
        observed: noon(),
        updated: noon(),
        fields: vec![FieldLine {
            name: "statement".to_owned(),
            value: format!("Fact {id} holds"),
        }],
        acts: vec![FactAct::Confirm, FactAct::Dispute, FactAct::Pin],
    }
}

fn section(host: &mut Host) -> &mut BrainState {
    &mut host.state
}

fn send(host: &mut Host, intent: BrainIntent) {
    dispatch(host, intent);
}

const HOST: Section<Host> = Section {
    state: section,
    send,
};

fn view(host: &Host, _: &mut Cx<Host>) -> El {
    let t = SizeClass::Compact.tokens(tokens(BRAND, host.dark));
    let cards = if host.fact {
        fact_cards(t, &host.state, noon(), SizeClass::Compact, HOST)
    } else {
        brain_cards(t, &host.state, noon(), SizeClass::Compact, HOST)
    };
    col().w_full().children(cards)
}

fn read() -> Host {
    let mut host = Host::default();
    let rows = vec![
        fact("a", FactStatus::Candidate),
        fact("b", FactStatus::Confirmed),
    ];
    answer(
        &mut host,
        BrainAnswer::Facts(Box::new(FactsRead {
            rows,
            more: true,
            at: noon(),
        })),
    );
    answer(
        &mut host,
        BrainAnswer::Proposals(vec![ProposalRow {
            id: RowRef("p1".to_owned()),
            summary: "Merge the duplicates".to_owned(),
            analysis: "duplicates".to_owned(),
            kind: ProposalKind::Facts,
            state: ProposalState::Open,
            at: noon(),
        }]),
    );
    host
}

#[test]
fn every_language_answers_every_brain_card_word_with_the_same_placeholders() {
    assert_parity::<BrainCards>();
}

#[test]
fn the_facts_are_rows_with_their_status_and_what_the_list_offers() {
    for dark in [false, true] {
        let mut host = read();
        host.dark = dark;
        let rt = run(host, view, COMPACT, dark);
        assert_touch(&rt);
        assert_labelled(&rt);
        for key in [
            "brain-tabs",
            "brain-search",
            "brain-filter",
            "brain-add",
            "fact-a",
            "fact-a-status",
            "fact-b",
            "brain-more",
        ] {
            assert!(has(&rt, key), "the list draws {key}");
        }
    }
}

#[test]
fn a_fact_is_drawn_with_what_may_be_done_to_it() {
    let mut host = read();
    dispatch(&mut host, BrainIntent::Open(RowRef("a".to_owned())));
    answer(
        &mut host,
        BrainAnswer::Fact(Box::new(FactRead {
            row: fact("a", FactStatus::Candidate),
            timeline: Vec::new(),
        })),
    );
    host.fact = true;
    let rt = run(host, view, COMPACT, false);
    assert_touch(&rt);
    assert_labelled(&rt);
    for key in [
        "brain-fact-card",
        "brain-act-confirm",
        "brain-act-dispute",
        "brain-act-pin",
        "brain-edit-fields",
        "brain-erase",
    ] {
        assert!(has(&rt, key), "the fact draws {key}");
    }
    assert!(!has(&rt, "brain-act-retract"), "only what the host offers");
}

#[test]
fn the_proposals_carry_their_two_decisions() {
    let mut host = read();
    dispatch(&mut host, BrainIntent::Tab(BrainTab::Review));
    let rt = run(host, view, COMPACT, false);
    assert_touch(&rt);
    assert_labelled(&rt);
    assert!(has(&rt, "proposal-p1-approve") && has(&rt, "proposal-p1-reject"));
}

#[test]
fn a_brain_that_is_off_is_its_reason_with_nothing_to_press() {
    let mut host = Host::default();
    answer(
        &mut host,
        BrainAnswer::Refused {
            asked: BrainAsked::Read,
            problem: BrainProblem::Disabled,
        },
    );
    let rt = run(host, view, COMPACT, false);
    assert!(has(&rt, "brain-refused"));
    assert!(!has(&rt, "brain-add") && !has(&rt, "brain-tabs"));
}

#[test]
fn a_failed_read_offers_to_try_again() {
    let mut host = Host::default();
    answer(
        &mut host,
        BrainAnswer::Refused {
            asked: BrainAsked::Read,
            problem: BrainProblem::Unreachable,
        },
    );
    let rt = run(host, view, COMPACT, false);
    assert_touch(&rt);
    assert!(has(&rt, "brain-failed") && has(&rt, "brain-retry"));
}
