//! The Brain destination: listed only while the instance admits it (a
//! Brain it does not admit is the shared sidebar's disabled row), opened only
//! when admitted, read once the service confirms it is enabled, and a
//! decision drawn in flight and settled by the instance's answer.

use systemprompt_harness::client::screen::brain::{
    Availability, BrainFailure, Decision, DecisionOutcome, Load,
};
use systemprompt_harness::members::brain::{BrainFeed, BrainStatus};
use systemprompt_models::brain::BrainProposal;
use systemprompt_ui_views::brain::{BrainIntent, BrainLink};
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
    assert!(!model.ask);
    app.on(Event::Brain(BrainEvent::Proposals(Ok(Vec::new()))));
    assert_eq!(
        app.brain.model(true, chrono::Utc::now()).link,
        BrainLink::Online
    );
    brain::intent(&mut app, BrainIntent::AskForAccess);
    assert!(app.take_effects().is_empty());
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
