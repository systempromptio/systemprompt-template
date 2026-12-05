//! The working pane: opening a document binds the session to it and follows
//! its live channel, going back to a destination's list rebinds to the
//! section, closing stops following, the toggles record which side opened last,
//! a window file from before the pane opens it from the details panel's flag,
//! and a switch of session moves the binding to the new one.

use systemprompt_device::view::AccountStatus;
use systemprompt_device_members::work::model::WorkContext;
use systemprompt_ui_views::frame::FrameIntent;
use systemprompt_ui_views::frame::work::{DestinationView, Side, WorkIntent, WorkSubject};

use super::super::destinations::drive::DriveEffect;
use super::super::work::{WorkEffect, WorkRestore, WorkState, work};
use super::super::{Effect, Event, LiveApp, Prefs, Start, intents};
use super::sessions::row;
use super::{account, session, signed_in};

pub(super) const DOCUMENT: &str = "7d1c2b3a-4e5f-4a6b-8c7d-9e0f1a2b3c4d";

pub(super) fn open_session() -> LiveApp {
    let mut app = signed_in();
    app.on(Event::Started(Ok(row(3, 30))));
    app.take_effects();
    app
}

pub(super) fn document() -> WorkSubject {
    WorkSubject::Document {
        id: DOCUMENT.to_owned(),
        title: "Plan.md".to_owned(),
    }
}

fn binds_document(effects: &[Effect], to: &str) -> bool {
    effects.iter().any(|e| {
        matches!(
            e,
            Effect::Work(WorkEffect::BindWork { context: Some(WorkContext::Document { id, .. }), .. })
                if id == to
        )
    })
}

fn binds_section(effects: &[Effect], to: &str) -> bool {
    effects.iter().any(|e| {
        matches!(
            e,
            Effect::Work(WorkEffect::BindWork { context: Some(WorkContext::Section { key, .. }), .. })
                if key == to
        )
    })
}

fn unbinds(effects: &[Effect]) -> bool {
    effects
        .iter()
        .any(|e| matches!(e, Effect::Work(WorkEffect::BindWork { context: None, .. })))
}

#[test]
fn opening_a_document_binds_the_session_and_watches_it() {
    let mut app = open_session();
    work(&mut app, WorkIntent::Open(document()));
    assert!(app.work.side.open);
    assert_eq!(app.work.last_opened, Side::Pane);
    let effects = app.take_effects();
    assert!(binds_document(&effects, DOCUMENT));
    assert!(
        effects
            .iter()
            .any(|e| matches!(e, Effect::Work(WorkEffect::WatchDocument(id)) if id == DOCUMENT))
    );
    assert!(
        effects
            .iter()
            .any(|e| matches!(e, Effect::Work(WorkEffect::LoadProposals(id)) if id == DOCUMENT))
    );
    assert!(
        effects
            .iter()
            .any(|e| matches!(e, Effect::Drive(DriveEffect::Preview(_))))
    );
}

#[test]
fn going_back_to_a_destination_list_rebinds_to_the_section() {
    let mut app = open_session();
    work(
        &mut app,
        WorkIntent::Open(WorkSubject::Destination(DestinationView::Drive)),
    );
    assert!(binds_section(&app.take_effects(), "drive"));
    work(&mut app, WorkIntent::Open(document()));
    app.take_effects();
    work(&mut app, WorkIntent::Back);
    let effects = app.take_effects();
    assert!(binds_section(&effects, "drive") && !unbinds(&effects));
    assert!(
        effects
            .iter()
            .any(|e| matches!(e, Effect::Work(WorkEffect::Unwatch)))
    );
    work(&mut app, WorkIntent::Forward);
    assert!(binds_document(&app.take_effects(), DOCUMENT));
}

#[test]
fn closing_the_pane_unbinds_and_stops_watching() {
    let mut app = open_session();
    work(&mut app, WorkIntent::Open(document()));
    app.take_effects();
    work(&mut app, WorkIntent::Close);
    assert!(!app.work.side.open);
    assert!(app.work.pane.is_empty());
    let effects = app.take_effects();
    assert!(unbinds(&effects));
    assert!(
        effects
            .iter()
            .any(|e| matches!(e, Effect::Work(WorkEffect::Unwatch)))
    );
    assert!(effects.iter().any(|e| matches!(e, Effect::SavePrefs(_))));
}

#[test]
fn clearing_the_binding_keeps_the_document_shown() {
    let mut app = open_session();
    work(&mut app, WorkIntent::Open(document()));
    app.take_effects();
    work(&mut app, WorkIntent::ClearBinding);
    let effects = app.take_effects();
    assert!(unbinds(&effects));
    assert!(
        !effects
            .iter()
            .any(|e| matches!(e, Effect::Work(WorkEffect::Unwatch)))
    );
    assert_eq!(app.work.pane.current(), Some(&document()));
    work(&mut app, WorkIntent::AskAbout);
    let effects = app.take_effects();
    assert!(binds_document(&effects, DOCUMENT));
    assert!(effects.iter().any(|e| matches!(e, Effect::FocusInput)));
}

#[test]
fn the_toggles_record_the_side_opened_last() {
    let mut app = open_session();
    assert!(app.work.sidebar.open);
    work(&mut app, WorkIntent::TogglePane);
    assert!(app.work.side.open);
    assert_eq!(app.work.last_opened, Side::Pane);
    assert!(matches!(
        app.work.pane.current(),
        Some(WorkSubject::SessionDetails { .. })
    ));
    work(&mut app, WorkIntent::ToggleSidebar);
    assert!(!app.work.sidebar.open);
    assert!(!app.sidebar_open());
    work(&mut app, WorkIntent::ToggleSidebar);
    assert_eq!(app.work.last_opened, Side::Sidebar);
    work(&mut app, WorkIntent::ResizePane(9_000.0));
    assert!(app.work.side.width <= systemprompt_ui_views::frame::work::PANE_MAX);
    assert!(
        app.take_effects()
            .iter()
            .any(|e| matches!(e, Effect::SavePrefs(_)))
    );
}

#[test]
fn a_window_file_from_before_the_pane_opens_it_from_the_details_flag() {
    let old: Prefs =
        serde_json::from_str(r#"{"window":null,"project":null,"model":null,"inspector":true}"#)
            .unwrap_or_else(|e| panic!("{e}"));
    let state = WorkState::restore(&old);
    assert!(state.side.open);
    assert!(state.sidebar.open);
    assert_eq!(state.last_opened, Side::Pane);
    let saved = WorkRestore {
        pane_open: false,
        pane_width: 500.0,
        ..WorkRestore::default()
    };
    let again = WorkState::restore(&Prefs {
        work: Some(saved),
        inspector: true,
        ..Prefs::default()
    });
    assert!(!again.side.open);
    assert!((again.side.width - 500.0).abs() < f32::EPSILON);
    let app = LiveApp::new(Start {
        accounts: account(AccountStatus::SignedIn),
        prefs: old,
        ..Start::default()
    });
    assert!(app.work.side.open);
}

#[test]
fn a_switch_of_session_moves_the_binding() {
    let mut app = open_session();
    work(&mut app, WorkIntent::Open(document()));
    app.take_effects();
    intents::frame(&mut app, FrameIntent::SelectSession(session(4)));
    let effects = app.take_effects();
    assert!(effects.iter().any(|e| matches!(
        e,
        Effect::Work(WorkEffect::BindWork { session: s, context: None }) if *s == session(3)
    )));
    assert!(effects.iter().any(|e| matches!(
        e,
        Effect::Work(WorkEffect::BindWork { session: s, context: Some(_) }) if *s == session(4)
    )));
    assert!(
        effects
            .iter()
            .any(|e| matches!(e, Effect::Work(WorkEffect::LoadArtifacts(s)) if *s == session(4)))
    );
}
