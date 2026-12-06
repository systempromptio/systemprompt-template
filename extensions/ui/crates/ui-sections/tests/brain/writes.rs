// Every press of the Brain that changes it: what stands over the page, what
// is refused before it is sent, and what the host is asked.

use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_sections::brain::{
    About, BrainAnswer as A, BrainIntent as I, BrainRequest as R, DraftProblem, EnterDraft,
    FactAct, FieldLine, Over, ProposalState, Ruling, Write, field_lines, parse_fields,
};

use super::{Fake, at, proposal, three};

fn line(name: &str, value: &str) -> FieldLine {
    FieldLine {
        name: name.to_owned(),
        value: value.to_owned(),
    }
}

#[test]
fn an_act_without_a_reason_is_sent_at_once_and_one_at_a_time() {
    let mut fake = Fake::opened();
    let sent = R::Act {
        fact: at("a"),
        act: FactAct::Confirm,
        reason: String::new(),
    };
    assert_eq!(fake.press(I::Act(FactAct::Confirm)), [sent]);
    assert_eq!(fake.state.acting, Some(FactAct::Confirm));
    assert_eq!(fake.press(I::Act(FactAct::Pin)), [], "one is in flight");
}

#[test]
fn an_act_the_host_does_not_offer_or_with_no_fact_open_is_not_sent() {
    let mut fake = Fake::opened();
    assert_eq!(
        fake.press(I::Act(FactAct::Unpin)),
        [],
        "the fact is not pinned"
    );
    let mut closed = Fake::read(three(), false);
    assert_eq!(closed.press(I::Act(FactAct::Confirm)), []);
    assert_eq!(closed.press(I::AskErase), []);
    assert_eq!(closed.state.over, None);
}

#[test]
fn a_dispute_asks_for_its_reason_and_is_not_sent_without_one() {
    let mut fake = Fake::opened();
    fake.state.reason.text = "left from before".to_owned();
    assert_eq!(fake.press(I::Act(FactAct::Dispute)), []);
    assert_eq!(fake.state.over, Some(Over::Reason(FactAct::Dispute)));
    assert_eq!(fake.state.reason.text, "", "the field starts empty");
    assert_eq!(fake.press(I::SubmitReason), []);
    assert_eq!(fake.state.draft_problem, Some(DraftProblem::Reason));
    fake.state.reason.text = "  the client changed  ".to_owned();
    let sent = R::Act {
        fact: at("a"),
        act: FactAct::Dispute,
        reason: "the client changed".to_owned(),
    };
    assert_eq!(fake.press(I::SubmitReason), [sent]);
    assert_eq!(fake.state.over, None);
    assert_eq!(fake.state.draft_problem, None);
}

#[test]
fn a_retraction_may_go_without_a_reason() {
    let mut fake = Fake::opened();
    fake.press(I::Act(FactAct::Retract));
    let sent = R::Act {
        fact: at("a"),
        act: FactAct::Retract,
        reason: String::new(),
    };
    assert_eq!(fake.press(I::SubmitReason), [sent]);
}

#[test]
fn a_new_fact_is_read_from_its_form_and_refused_until_it_is_whole() {
    let mut fake = Fake::read(three(), false);
    fake.state.kind.text = "stale".to_owned();
    assert_eq!(fake.press(I::AddFact), []);
    assert_eq!(fake.state.over, Some(Over::Enter));
    assert_eq!(fake.state.kind.text, "", "the form starts empty");
    assert_eq!(fake.press(I::SubmitFact), []);
    assert_eq!(fake.state.draft_problem, Some(DraftProblem::Kind));
    fake.state.kind.text = "decision".to_owned();
    fake.state.subject.text = "acme".to_owned();
    fake.press(I::SubmitFact);
    assert_eq!(fake.state.draft_problem, Some(DraftProblem::Subject));
    fake.state.subject.text = " client : acme ".to_owned();
    fake.press(I::SubmitFact);
    assert_eq!(fake.state.draft_problem, Some(DraftProblem::NoFields));
    fake.state.fields.text = "statement: Acme invoices quarterly\n\nno colon here".to_owned();
    fake.press(I::SubmitFact);
    assert_eq!(
        fake.state.draft_problem,
        Some(DraftProblem::Field { line: 3 })
    );
    fake.state.fields.text = "statement: Acme invoices quarterly\nterm: 30 days".to_owned();
    let draft = EnterDraft {
        kind: "decision".to_owned(),
        subject: About {
            kind: "client".to_owned(),
            id: "acme".to_owned(),
        },
        fields: vec![
            line("statement", "Acme invoices quarterly"),
            line("term", "30 days"),
        ],
    };
    assert_eq!(fake.press(I::SubmitFact), [R::Enter(draft)]);
    assert_eq!(fake.state.saving, Some(Write::Enter));
    assert_eq!(fake.press(I::SubmitFact), [], "one is in flight");
    assert_eq!(fake.state.over, Some(Over::Enter), "until the host answers");
}

#[test]
fn the_fields_are_edited_from_what_the_fact_holds() {
    let mut fake = Fake::opened();
    assert_eq!(fake.press(I::EditFields), []);
    assert_eq!(fake.state.over, Some(Over::Edit));
    assert_eq!(fake.state.edit.text, "statement: Fact a holds");
    fake.state.edit.text = "statement: Fact a held\nurl: https://a.example".to_owned();
    let sent = R::Edit {
        fact: at("a"),
        fields: vec![
            line("statement", "Fact a held"),
            line("url", "https://a.example"),
        ],
    };
    assert_eq!(fake.press(I::SaveFields), [sent]);
    assert_eq!(fake.state.saving, Some(Write::Edit));
    fake.hear(A::Done(systemprompt_ui_sections::brain::Done::Edited));
    assert_eq!(fake.state.over, None);
    assert_eq!(fake.state.saving, None);
}

#[test]
fn field_lines_round_trip_and_a_value_keeps_its_colons() {
    let fields = vec![line("url", "https://a.example"), line("note", "")];
    assert_eq!(parse_fields(&field_lines(&fields)), Ok(fields));
    assert_eq!(
        parse_fields(": nameless"),
        Err(DraftProblem::Field { line: 1 })
    );
    assert_eq!(
        DraftProblem::Field { line: 2 }.text(Locale::En),
        "Line 2 is not written as name: value."
    );
}

#[test]
fn an_erasure_is_sent_only_from_its_question() {
    let mut fake = Fake::opened();
    assert_eq!(fake.press(I::Erase), [], "not asked yet");
    assert_eq!(fake.press(I::AskErase), []);
    assert_eq!(fake.state.over, Some(Over::Erase));
    assert_eq!(fake.press(I::Dismiss), []);
    assert_eq!(fake.press(I::Erase), [], "the question was put away");
    fake.press(I::AskErase);
    assert_eq!(fake.press(I::Erase), [R::Erase(at("a"))]);
    assert_eq!(fake.state.saving, Some(Write::Erase));
    assert_eq!(fake.state.over, None);
}

#[test]
fn only_an_open_proposal_is_decided_and_one_at_a_time() {
    let mut fake = Fake::read(three(), false);
    fake.hear(A::Proposals(vec![
        proposal("p1", ProposalState::Open),
        proposal("p2", ProposalState::Open),
        proposal("p3", ProposalState::Approved),
    ]));
    assert_eq!(fake.state.open_proposals(), 2);
    assert_eq!(fake.press(I::Approve(at("p3"))), [], "already decided");
    let sent = R::Decide {
        proposal: at("p1"),
        verdict: Ruling::Reject,
    };
    assert_eq!(fake.press(I::Reject(at("p1"))), [sent]);
    assert_eq!(fake.state.deciding_on(&at("p1")), Some(Ruling::Reject));
    assert_eq!(fake.state.deciding_on(&at("p2")), None);
    assert_eq!(fake.press(I::Approve(at("p2"))), [], "one is in flight");
}

#[test]
fn a_request_names_what_its_refusal_answers() {
    use systemprompt_ui_sections::brain::{BrainAsked, FactFilter};
    assert_eq!(
        R::Narrow(FactFilter::default()).asked(),
        Some(BrainAsked::Read)
    );
    assert_eq!(R::Open(at("a")).asked(), Some(BrainAsked::Fact));
    assert_eq!(R::Erase(at("a")).asked(), Some(BrainAsked::Erase));
    assert_eq!(R::Close.asked(), None);
}
