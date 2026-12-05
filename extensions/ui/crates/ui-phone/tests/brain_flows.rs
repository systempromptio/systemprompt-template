// The Brain against core's scripted instance: the phone signs in, opens
// the Brain from the drawer, lists the facts the instance holds, opens one
// and pins it, enters another, erases the first, and approves a proposal,
// all through the live client, with no unscripted request; and an instance
// whose brain is off reads as its reason.

use serde_json::{Map, Value};
use systemprompt_identifiers::FactKindId;
use systemprompt_models::brain::{EnteredFact, EnteredStatus, FactScope, SubjectKey};
use systemprompt_scripted_instance::ScriptedInstance;
use systemprompt_ui_phone::components::theme::rune::{Runtime, TextEdit};
use systemprompt_ui_phone::{Destination, PhoneState, Screen};
use systemprompt_ui_sections::brain::{
    BrainIntent, BrainLoad, BrainNotice, BrainTab, Done, FactAct, ProposalState, Ruling,
};

use crate::flows::{phone, sign_in, until};
use crate::support::{has, settle, tap, words};

fn entered(subject: &str, statement: &str) -> EnteredFact {
    let mut fields = Map::new();
    fields.insert("statement".to_owned(), Value::String(statement.to_owned()));
    EnteredFact {
        kind: FactKindId::try_new("decision").expect("a kind id"),
        subject: SubjectKey::try_new("client".to_owned(), subject.to_owned()).expect("a subject"),
        fields,
        scope: FactScope::Org,
        topics: Vec::new(),
        status: EnteredStatus::default(),
        observed_at: None,
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn the_facts_are_listed_opened_changed_entered_and_erased() {
    let instance = ScriptedInstance::builder()
        .brain_fact(entered("acme", "Acme renews every March"))
        .brain_fact(entered("globex", "Globex pays net 60"))
        .brain_proposal("Merge the duplicates about Acme")
        .start()
        .await
        .expect("the instance starts");
    let (mut rt, platform) = phone(&instance);
    sign_in(&mut rt, &platform, &instance).await;
    rt.update(|s, _| s.go(Destination::Brain));
    until(&mut rt, "the facts and the proposals", |s| {
        s.brain.rows().len() == 2 && s.brain.open_proposals() == 1
    })
    .await;
    the_first_fact_is_opened_and_pinned(&mut rt, &instance).await;
    the_fact_is_erased_and_another_entered(&mut rt, &instance).await;
    a_proposal_is_approved(&mut rt).await;
    assert!(
        instance.unscripted_requests().is_empty(),
        "{:?}",
        instance.unscripted_requests()
    );
}

#[expect(
    clippy::future_not_send,
    reason = "the test drives its runtime on one thread"
)]
async fn the_first_fact_is_opened_and_pinned(
    rt: &mut Runtime<PhoneState>,
    instance: &ScriptedInstance,
) {
    rt.frame(1.0 / 60.0);
    assert_eq!(rt.state.brain.load(), BrainLoad::Ready);
    let first = rt.state.brain.rows()[0].id.clone();
    let key = format!("fact-{}", first.0);
    assert!(has(rt, &key), "{}", words(rt));

    tap(rt, &key);
    until(rt, "the fact's page with its timeline", |s| {
        s.routes.top() == &Screen::Fact(first.0.clone())
            && s.brain
                .opened
                .as_ref()
                .is_some_and(|o| o.timeline.is_some())
    })
    .await;
    rt.update(|s, _| s.brain_intent(BrainIntent::Act(FactAct::Pin)));
    until(rt, "the pin to be done", |s| {
        s.brain.notice == Some(BrainNotice::Done(Done::Acted(FactAct::Pin)))
    })
    .await;
    assert!(
        instance
            .brain_facts()
            .iter()
            .any(|f| f.id.as_str() == first.0 && f.pinned),
        "the instance holds it pinned"
    );
    until(rt, "the page to show it pinned", |s| {
        s.brain.open_row().is_some_and(|row| row.pinned)
    })
    .await;
}

#[expect(
    clippy::future_not_send,
    reason = "the test drives its runtime on one thread"
)]
async fn the_fact_is_erased_and_another_entered(
    rt: &mut Runtime<PhoneState>,
    instance: &ScriptedInstance,
) {
    rt.update(|s, _| s.brain_intent(BrainIntent::AskErase));
    settle(rt);
    assert!(has(rt, "brain-erase-ask-confirm"));
    rt.update(|s, _| s.brain_intent(BrainIntent::Erase));
    until(rt, "the erasure to take the page", |s| {
        s.routes.top() == &Screen::Brain && s.brain.rows().len() == 1
    })
    .await;
    assert_eq!(instance.brain_facts().len(), 1);

    rt.update(|s, _| {
        s.brain_intent(BrainIntent::AddFact);
        s.brain.kind = TextEdit::new("decision");
        s.brain.subject = TextEdit::new("client:initech");
        s.brain.fields = TextEdit::new("statement: Initech is on the legacy plan");
        s.brain_intent(BrainIntent::SubmitFact);
    });
    until(rt, "the new fact to be taken", |s| {
        s.brain.notice == Some(BrainNotice::Done(Done::Entered))
    })
    .await;
    assert!(
        instance
            .brain_facts()
            .iter()
            .any(|f| f.statement == "Initech is on the legacy plan"),
        "the instance holds what was entered"
    );
}

#[expect(
    clippy::future_not_send,
    reason = "the test drives its runtime on one thread"
)]
async fn a_proposal_is_approved(rt: &mut Runtime<PhoneState>) {
    rt.update(|s, _| s.brain_intent(BrainIntent::Tab(BrainTab::Review)));
    settle(rt);
    let proposal = rt
        .state
        .brain
        .proposals_in(ProposalState::Open)
        .next()
        .expect("an open proposal")
        .id
        .clone();
    tap(rt, &format!("proposal-{}-approve", proposal.0));
    until(rt, "the approval to be done", |s| {
        s.brain.notice == Some(BrainNotice::Done(Done::Decided(Ruling::Approve)))
    })
    .await;
}

#[tokio::test(flavor = "multi_thread")]
async fn a_brain_the_instance_has_off_reads_as_its_reason() {
    let instance = ScriptedInstance::builder()
        .brain_disabled()
        .start()
        .await
        .expect("the instance starts");
    let (mut rt, platform) = phone(&instance);
    sign_in(&mut rt, &platform, &instance).await;
    rt.update(|s, _| s.go(Destination::Brain));
    until(&mut rt, "the refusal", |s| {
        matches!(s.brain.load(), BrainLoad::Refused { .. })
    })
    .await;
    rt.frame(1.0 / 60.0);
    assert!(has(&rt, "brain-refused") && !has(&rt, systemprompt_ui_phone::view::CREATE_KEY));
}
