//! The Brain destination: listed only while the instance admits it (a
//! Brain it does not admit is the shared sidebar's disabled row), opened only
//! when admitted, read once the service confirms it is enabled, and a
//! decision drawn in flight and settled by the instance's answer.

use systemprompt_harness::client::screen::brain::{
    Availability, BrainFailure, Decision, DecisionOutcome, Load,
};
use systemprompt_harness::members::brain::{BrainFeed, BrainStatus};
use systemprompt_models::brain::BrainProposal;
use systemprompt_ui_views::brain::{BrainIntent, BrainLayout, BrainLink, FactAction};
use systemprompt_ui_views::components::theme::rune::TextEdit;
use systemprompt_ui_views::frame::FrameIntent;
use systemprompt_ui_views::transcript::RowRef;

use super::super::destinations::brain::{self, BrainEffect, BrainEvent, ID};
use super::super::destinations::page_key;
use super::super::{Effect, Event, LiveApp, intents};
use super::signed_in;

const PROPOSAL: &str = "0b6f2d4e-1a3c-4e5f-8a7b-9c0d1e2f3a4b";

fn enabled(ids: &[&str]) -> Event {
    Event::Enabled(Some(ids.iter().map(|id| (*id).to_owned()).collect()))
}

fn feed(status: BrainStatus) -> Event {
    Event::Brain(BrainEvent::Feed(BrainFeed {
        status,
        ..BrainFeed::default()
    }))
}

fn proposal() -> BrainProposal {
    serde_json::from_value(serde_json::json!({
        "id": PROPOSAL,
        "analysis": "weekly-review",
        "kind": "fact_actions",
        "status": "open",
        "summary": "Acme invoices quarterly",
        "body": {},
        "created_at": "2026-01-01T00:00:00Z",
        "decided_by": null,
        "decided_at": null
    }))
    .unwrap_or_else(|e| panic!("{e}"))
}

fn admitted_and_ready() -> LiveApp {
    let mut app = signed_in();
    app.on(enabled(&[ID]));
    app.on(feed(BrainStatus::Enabled));
    app.take_effects();
    app
}

#[test]
fn the_brain_is_listed_only_when_admitted_and_disabled_otherwise() {
    let mut app = signed_in();
    assert!(brain::entry(&app).is_none());
    app.on(enabled(&["governance"]));
    assert!(brain::entry(&app).is_none());
    let row = app.destinations().into_iter().find(|d| d.id == ID);
    assert!(row.is_some_and(|d| d.unavailable.is_some()));
    app.on(enabled(&[ID]));
    let detached = brain::entry(&app).unwrap_or_else(|| panic!("listed"));
    assert!(
        detached.unavailable.is_some(),
        "a Brain not yet attached says why on its row"
    );
    app.on(feed(BrainStatus::Enabled));
    let open = brain::entry(&app).unwrap_or_else(|| panic!("listed"));
    assert!(open.unavailable.is_none());
    assert_eq!(app.destinations().iter().filter(|d| d.id == ID).count(), 1);
}

#[test]
fn a_brain_not_admitted_takes_no_press() {
    let mut app = signed_in();
    app.on(enabled(&["governance"]));
    app.take_effects();
    intents::frame(&mut app, FrameIntent::OpenDestination(ID.to_owned()));
    assert!(!brain::is_open(&app));
    assert!(
        app.take_effects()
            .iter()
            .all(|e| matches!(e, Effect::WakeToasts(_))),
        "only the toast that says why"
    );
    assert_eq!(app.toasts.queue.shown().len(), 1);
    assert_eq!(
        app.brain.availability(brain::admitted(&app)),
        Availability::Withheld
    );
}

#[test]
fn the_brain_reads_once_the_service_confirms_it_is_enabled() {
    let mut app = signed_in();
    app.on(enabled(&[ID]));
    app.take_effects();
    intents::frame(&mut app, FrameIntent::OpenDestination(ID.to_owned()));
    assert!(brain::is_open(&app));
    assert!(
        !app.take_effects()
            .iter()
            .any(|e| matches!(e, Effect::Brain(_)))
    );
    app.on(feed(BrainStatus::Enabled));
    let effects = app.take_effects();
    assert!(
        effects
            .iter()
            .any(|e| matches!(e, Effect::Brain(BrainEffect::Proposals)))
    );
    assert!(
        effects
            .iter()
            .any(|e| matches!(e, Effect::Brain(BrainEffect::Facts { .. })))
    );
}

#[test]
fn a_decision_is_drawn_in_flight_and_a_refusal_stays_on_its_card() {
    let mut app = admitted_and_ready();
    app.on(Event::Brain(BrainEvent::Proposals(Ok(vec![proposal()]))));
    assert_eq!(
        brain::entry(&app).and_then(|d| d.count),
        None,
        "a member is not asked to decide proposals"
    );
    app.on(super::brain_reads::overview("global"));
    app.take_effects();
    assert_eq!(brain::entry(&app).and_then(|d| d.count), Some(1));
    let card = RowRef(PROPOSAL.to_owned());
    brain::intent(&mut app, BrainIntent::Accept(card.clone()));
    assert!(matches!(
        &app.take_effects()[..],
        [Effect::Brain(BrainEffect::Decide { approve: true, .. })]
    ));
    let model = app.brain.model(true, chrono::Utc::now());
    assert_eq!(model.queue.pending_on(&card), Some(Decision::Approve));
    let id = app
        .brain
        .proposal_id(&card)
        .unwrap_or_else(|| panic!("held"));
    app.on(Event::Brain(BrainEvent::Decided {
        id,
        result: Err(BrainFailure::Forbidden),
    }));
    let model = app.brain.model(true, chrono::Utc::now());
    assert_eq!(
        model.queue.refused_on(&card),
        Some((Decision::Approve, BrainFailure::Forbidden))
    );
    assert!(matches!(
        app.brain.inbox.outcome,
        Some(DecisionOutcome::Failed(..))
    ));
}

#[test]
fn a_disabled_brain_drops_what_it_held() {
    let mut app = admitted_and_ready();
    app.on(Event::Brain(BrainEvent::Proposals(Ok(vec![proposal()]))));
    app.on(feed(BrainStatus::Disabled));
    assert_eq!(app.brain.inbox.proposals, Load::Idle);
    assert_eq!(app.brain.availability(true), Availability::Disabled);
    assert!(brain::entry(&app).is_some_and(|d| d.count.is_none()));
}

#[test]
fn a_brain_turned_off_says_so_on_its_row() {
    let mut app = admitted_and_ready();
    app.on(feed(BrainStatus::Disabled));
    assert!(brain::entry(&app).is_some_and(|d| d.unavailable.is_some()));
}

#[test]
fn a_search_that_is_not_a_filter_says_why_in_place_until_cleared() {
    let mut app = admitted_and_ready();
    app.brain.search = TextEdit::new(":");
    brain::intent(&mut app, BrainIntent::Search);
    assert!(app.take_effects().is_empty());
    assert!(
        app.brain
            .model(true, chrono::Utc::now())
            .invalid_search
            .is_some()
    );
    brain::intent(&mut app, BrainIntent::ClearFilters);
    assert!(
        app.brain
            .model(true, chrono::Utc::now())
            .invalid_search
            .is_none()
    );
}

#[test]
fn the_page_is_offline_while_the_instance_cannot_be_reached_and_asks_for_nothing() {
    let mut app = admitted_and_ready();
    assert_eq!(
        app.brain.model(true, chrono::Utc::now()).link,
        BrainLink::Online
    );
    app.on(Event::Brain(BrainEvent::Proposals(Err(
        BrainFailure::Unreachable,
    ))));
    let model = app.brain.model(true, chrono::Utc::now());
    assert_eq!(model.link, BrainLink::Offline { saved: None });
    app.on(Event::Brain(BrainEvent::Proposals(Ok(Vec::new()))));
    assert_eq!(
        app.brain.model(true, chrono::Utc::now()).link,
        BrainLink::Online
    );
}

#[test]
fn the_brain_keys_act_while_its_page_is_open() {
    use systemprompt_ui_views::components::theme::rune::edit::Mods;
    use systemprompt_ui_views::components::theme::rune::{Key, KeyEvent};
    let mut app = admitted_and_ready();
    intents::frame(&mut app, FrameIntent::OpenDestination(ID.to_owned()));
    app.take_effects();
    let mut mods = Mods {
        cmd: true,
        ..Mods::default()
    };
    if cfg!(target_os = "macos") {
        mods.logo = true;
    } else {
        mods.ctrl = true;
    }
    assert!(page_key(
        &mut app,
        &KeyEvent {
            key: Key::Text("r".to_owned()),
            mods
        }
    ));
    let effects = app.take_effects();
    assert!(
        effects
            .iter()
            .any(|e| matches!(e, Effect::Brain(BrainEffect::Proposals)))
    );
}

const FACT: &str = "m_1c2d3e4f5a6b4c7d8e9f0a1b2c3d4e5f";
const PERSON: &str = "2d3e4f5a-6b7c-4d8e-9f0a-1b2c3d4e5f6a";

// Why: the Brain open in the centre with one fact listed, in the status
// and pin given.
fn listed(status: &str, pinned: bool) -> LiveApp {
    listed_as(status, pinned, Some(true))
}

fn listed_as(status: &str, pinned: bool, governs: Option<bool>) -> LiveApp {
    let mut app = admitted_and_ready();
    intents::frame(&mut app, FrameIntent::OpenDestination(ID.to_owned()));
    let generation = app
        .take_effects()
        .into_iter()
        .filter_map(|e| match e {
            Effect::Brain(BrainEffect::Facts { generation, .. }) => Some(generation),
            _ => None,
        })
        .next_back()
        .unwrap_or_else(|| panic!("the facts were read"));
    let page = serde_json::json!({
        "facts": [{
            "id": FACT,
            "kind": "decision",
            "subject": { "kind": "client", "id": "acme" },
            "scope": { "level": "org" },
            "statement": "Acme invoices quarterly",
            "fields": {},
            "source": { "type": "entered_by", "user_id": PERSON },
            "topics": ["billing"],
            "status": status,
            "confirmed_by": null,
            "confirmed_at": null,
            "importance_base": 0.5,
            "observed_at": "2026-01-01T00:00:00Z",
            "valid_from": null,
            "valid_to": null,
            "review_after": null,
            "retention_until": null,
            "legal_hold": false,
            "identity_hash": "a1",
            "statement_hash": "b2",
            "revision": 1,
            "pinned": pinned,
            "owner_user_id": null,
            "created_at": "2026-01-01T00:00:00Z",
            "updated_at": "2026-01-01T00:00:00Z"
        }],
        "next": null
    });
    let mut page = page;
    if let Some(governs) = governs {
        page["facts"][0]["can_govern"] = serde_json::Value::Bool(governs);
    }
    let page = serde_json::from_value(page).unwrap_or_else(|e| panic!("{e}"));
    app.on(Event::Brain(BrainEvent::Facts {
        generation,
        result: Ok(page),
    }));
    app.take_effects();
    app
}

fn acts(app: &mut LiveApp) -> Vec<FactAction> {
    app.take_effects()
        .into_iter()
        .filter_map(|e| match e {
            Effect::Brain(BrainEffect::Act { action, .. }) => Some(action),
            _ => None,
        })
        .collect()
}

fn fact_id(_: &LiveApp) -> systemprompt_identifiers::BrainFactId {
    brain::fact_id(&RowRef(FACT.to_owned())).unwrap_or_else(|| panic!("the fact is listed"))
}

#[test]
fn a_listed_fact_says_what_can_be_done_to_it_and_what_ties_it() {
    let app = listed("proposed", false);
    let model = app.brain.model(true, chrono::Utc::now());
    let rows = model.facts.ready().cloned().unwrap_or_default();
    let row = rows.first().unwrap_or_else(|| panic!("one fact"));
    assert!(row.can_confirm);
    assert!(row.can_remove);
    assert_eq!(row.topics, vec!["billing".to_owned()]);
    assert_eq!(row.source_key, None, "entered by hand shares no source");
    let confirmed = listed("confirmed", false);
    let model = confirmed.brain.model(true, chrono::Utc::now());
    assert!(
        model
            .facts
            .ready()
            .and_then(|rows| rows.first())
            .is_some_and(|row| !row.can_confirm && row.can_remove)
    );
    let retired = listed("retired", false);
    let model = retired.brain.model(true, chrono::Utc::now());
    assert!(
        model
            .facts
            .ready()
            .and_then(|rows| rows.first())
            .is_some_and(|row| !row.can_confirm && !row.can_remove)
    );
}

#[test]
fn confirming_a_fact_is_drawn_in_flight_and_reads_the_facts_again() {
    let mut app = listed("proposed", false);
    let card = RowRef(FACT.to_owned());
    brain::intent(&mut app, BrainIntent::Confirm(card.clone()));
    assert_eq!(acts(&mut app), vec![FactAction::Confirm]);
    let model = app.brain.model(true, chrono::Utc::now());
    assert_eq!(model.acting_on(&card), Some(FactAction::Confirm));
    brain::intent(&mut app, BrainIntent::Confirm(card));
    assert!(acts(&mut app).is_empty(), "one change at a time");
    let id = fact_id(&app);
    app.on(Event::Brain(BrainEvent::Acted {
        id,
        action: FactAction::Confirm,
        result: Ok(()),
    }));
    assert!(app.brain.acting.is_none());
    assert!(
        app.take_effects()
            .iter()
            .any(|e| matches!(e, Effect::Brain(BrainEffect::Facts { .. })))
    );
}

#[test]
fn a_refused_change_stays_on_its_card_and_reads_nothing() {
    let mut app = listed("proposed", false);
    let card = RowRef(FACT.to_owned());
    brain::intent(&mut app, BrainIntent::Confirm(card.clone()));
    app.take_effects();
    let id = fact_id(&app);
    app.on(Event::Brain(BrainEvent::Acted {
        id,
        action: FactAction::Confirm,
        result: Err(BrainFailure::Forbidden),
    }));
    let model = app.brain.model(true, chrono::Utc::now());
    assert_eq!(model.acting_on(&card), None);
    assert_eq!(model.refused_on(&card), Some(BrainFailure::Forbidden));
    assert!(
        !app.take_effects()
            .iter()
            .any(|e| matches!(e, Effect::Brain(BrainEffect::Facts { .. })))
    );
}

#[test]
fn a_fact_is_removed_only_after_it_is_asked_twice() {
    let mut app = listed("confirmed", false);
    let card = RowRef(FACT.to_owned());
    brain::intent(&mut app, BrainIntent::AskRemove(card.clone()));
    assert!(acts(&mut app).is_empty(), "asking sends nothing");
    assert_eq!(app.brain.removing, Some(card.clone()));
    brain::intent(&mut app, BrainIntent::KeepFact);
    assert_eq!(app.brain.removing, None);
    assert_eq!(acts(&mut app), Vec::<FactAction>::new());
    brain::intent(&mut app, BrainIntent::AskRemove(card.clone()));
    brain::intent(&mut app, BrainIntent::Remove(card));
    assert_eq!(acts(&mut app), vec![FactAction::Retract]);
    assert_eq!(app.brain.removing, None);
}

#[test]
fn the_pin_follows_what_the_fact_already_is() {
    let mut loose = listed("confirmed", false);
    brain::intent(&mut loose, BrainIntent::TogglePin(RowRef(FACT.to_owned())));
    assert_eq!(acts(&mut loose), vec![FactAction::Pin]);
    let mut pinned = listed("confirmed", true);
    brain::intent(&mut pinned, BrainIntent::TogglePin(RowRef(FACT.to_owned())));
    assert_eq!(acts(&mut pinned), vec![FactAction::Unpin]);
}

#[test]
fn the_centre_s_layout_is_kept_by_the_window() {
    let mut app = listed("confirmed", false);
    assert_eq!(app.brain.layout, BrainLayout::List);
    brain::intent(&mut app, BrainIntent::Show(BrainLayout::Graph));
    assert_eq!(
        app.brain.model(true, chrono::Utc::now()).layout,
        BrainLayout::Graph
    );
}

#[test]
fn clearing_an_optional_field_sends_null_so_core_removes_it() {
    use systemprompt_ui_views::brain::{FactFieldKind, FieldInput, FieldsForm, KindField};
    let mut app = listed("confirmed", false);
    let id = fact_id(&app);
    let field = |name: &str, required| KindField {
        name: name.to_owned(),
        label: name.to_owned(),
        kind: FactFieldKind::Text,
        required,
        fixed: false,
    };
    app.brain.editing = Some(id);
    app.brain.edit_form = FieldsForm {
        fields: vec![
            FieldInput::of(&field("summary", true), "kept"),
            FieldInput::of(&field("note", false), ""),
        ],
        ..FieldsForm::default()
    };
    app.take_effects();
    brain::intent(&mut app, BrainIntent::SaveFields);
    let sent = app
        .take_effects()
        .into_iter()
        .find_map(|e| match e {
            Effect::Brain(BrainEffect::Edit { fields, .. }) => Some(*fields),
            _ => None,
        })
        .unwrap_or_else(|| panic!("an edit is sent"));
    assert_eq!(sent.get("note"), Some(&serde_json::Value::Null));
    assert_eq!(
        sent.get("summary"),
        Some(&serde_json::Value::String("kept".to_owned()))
    );
}

#[test]
fn a_late_save_of_another_fact_keeps_the_open_edit() {
    let mut app = listed("confirmed", false);
    let id = fact_id(&app);
    let other = systemprompt_identifiers::BrainFactId::try_new(
        "m_9c2d3e4f5a6b4c7d8e9f0a1b2c3d4e5f".to_owned(),
    )
    .unwrap_or_else(|_| panic!("an id"));
    app.brain.editing = Some(id.clone());
    app.on(Event::Brain(BrainEvent::Edited {
        id: other,
        result: Ok(()),
    }));
    assert_eq!(app.brain.editing, Some(id), "the open edit stays open");
}

fn global(app: &mut LiveApp, is_admin: bool) {
    app.on(super::brain_reads::overview_as(
        if is_admin { "global" } else { "caller" },
        Some(is_admin),
    ));
}

#[test]
fn a_reader_who_governs_nothing_sees_dispute_and_no_governing_action() {
    let mut app = listed_as("confirmed", false, None);
    global(&mut app, false);
    brain::intent(&mut app, BrainIntent::OpenFact(RowRef(FACT.to_owned())));
    let model = app.brain.model(true, chrono::Utc::now());
    let open = model.open.unwrap_or_else(|| panic!("the fact is open"));
    let row = open.acts.row.unwrap_or_else(|| panic!("its row"));
    assert!(
        !row.can_govern && !row.can_confirm && !row.can_remove,
        "an older server's missing field reads as not governing"
    );
    assert!(!open.acts.can_edit && !open.acts.can_erase);
    assert!(row.can_dispute(), "dispute needs only visibility");
    assert!(!model.admin);
}

#[test]
fn a_governing_reader_who_is_not_an_admin_acts_on_the_fact_but_sees_no_proposals() {
    let mut app = listed_as("candidate", false, Some(true));
    global(&mut app, false);
    brain::intent(&mut app, BrainIntent::OpenFact(RowRef(FACT.to_owned())));
    let model = app.brain.model(true, chrono::Utc::now());
    let open = model.open.unwrap_or_else(|| panic!("the fact is open"));
    let row = open.acts.row.unwrap_or_else(|| panic!("its row"));
    assert!(row.can_govern && row.can_confirm && row.can_remove);
    assert!(open.acts.can_edit && open.acts.can_erase);
    assert!(
        !model.admin,
        "everyone's recalls and the proposals stay hidden"
    );
    app.take_effects();
    brain::intent(
        &mut app,
        BrainIntent::Audience(systemprompt_ui_views::brain::RecallAudience::Everyone),
    );
    brain::intent(
        &mut app,
        BrainIntent::Tab(systemprompt_ui_views::brain::BrainTab::Activity),
    );
    let asked_everyone = app
        .take_effects()
        .into_iter()
        .any(|e| matches!(e, Effect::Brain(BrainEffect::Recalls { mine: false, .. })));
    assert!(!asked_everyone, "a non-admin reads only their own recalls");
}

#[test]
fn an_admin_is_told_by_the_overview_not_by_its_scope() {
    let mut app = listed_as("confirmed", false, Some(true));
    global(&mut app, true);
    assert!(app.brain.model(true, chrono::Utc::now()).admin);
    app.on(super::brain_reads::overview_as("global", None));
    assert!(
        !app.brain.model(true, chrono::Utc::now()).admin,
        "a global scope without is_admin is not an admin"
    );
}
