//! Artifacts in the working pane: one the running turn creates opens the
//! pane and a later version redraws it in place, a form's draft survives a
//! version with the same fields and is dropped when the fields change, and
//! a submit sends the typed values to the session as core's form
//! submission.

use systemprompt_engine::run::{EngineEvent, RunStatus};
use systemprompt_engine::store::{
    Artifact, ArtifactBody, ArtifactId, Cell as StoredCell, Change, FieldKind, FormField,
};
use systemprompt_ui_views::artifact::{ArtifactIntent, Cell, FormSubmission, FormValue};
use systemprompt_ui_views::frame::work::WorkSubject;

use super::super::work::{WorkEffect, WorkEvent, artifact, on_change, work_event};
use super::super::{Effect, Event, LiveApp};
use super::session;
use super::work_pane::open_session;

const ID: &str = "art-plan";

fn field(key: &str, label: &str) -> FormField {
    FormField {
        key: key.to_owned(),
        label: label.to_owned(),
        kind: FieldKind::Text,
        required: false,
        placeholder: None,
    }
}

fn form(version: u32, fields: Vec<FormField>) -> Artifact {
    Artifact {
        id: ArtifactId::new(ID),
        session_id: session(3),
        message_id: None,
        title: "Trip details".to_owned(),
        version,
        body: ArtifactBody::Form {
            fields,
            submit_label: None,
        },
        created: 0,
        updated: 0,
    }
}

fn running() -> LiveApp {
    let mut app = open_session();
    app.on(Event::Engine(vec![EngineEvent::Status {
        session: session(3),
        status: RunStatus::Busy,
    }]));
    app.take_effects();
    app
}

#[test]
fn an_artifact_from_the_running_turn_opens_the_pane_and_redraws_on_update() {
    let mut app = running();
    assert!(!app.work.side.open);
    on_change(
        &mut app,
        &Change::ArtifactUpdated(form(1, vec![field("city", "City")])),
    );
    assert!(app.work.side.open);
    assert!(matches!(app.work.pane.current(), Some(WorkSubject::Artifact { id, .. }) if id == ID));
    let effects = app.take_effects();
    assert!(effects.iter().any(|e| matches!(
        e,
        Effect::Work(WorkEffect::BindWork {
            context: Some(_),
            ..
        })
    )));
    on_change(
        &mut app,
        &Change::ArtifactUpdated(form(2, vec![field("city", "Town")])),
    );
    assert_eq!(app.work.artifacts.get(ID).map(|v| v.version), Some(2));
    assert!(matches!(app.work.pane.current(), Some(WorkSubject::Artifact { id, .. }) if id == ID));
    assert!(!app.work.pane.can_back());
}

#[test]
fn a_stale_form_draft_is_dropped_when_the_fields_change() {
    let mut app = open_session();
    on_change(
        &mut app,
        &Change::ArtifactUpdated(form(1, vec![field("city", "City")])),
    );
    app.work.draft_mut(ID).set_text("city", "Lisbon");
    on_change(
        &mut app,
        &Change::ArtifactUpdated(form(2, vec![field("city", "City")])),
    );
    assert_eq!(
        app.work.draft_mut(ID).edit("city").map(|e| e.text.clone()),
        Some("Lisbon".to_owned())
    );
    on_change(
        &mut app,
        &Change::ArtifactUpdated(form(3, vec![field("city", "City"), field("days", "Days")])),
    );
    assert!(!app.work.drafts.contains_key(ID));
}

#[test]
fn a_submitted_form_goes_to_the_session_as_its_typed_values() {
    let mut app = open_session();
    on_change(
        &mut app,
        &Change::ArtifactUpdated(form(1, vec![field("city", "City")])),
    );
    app.take_effects();
    let submission = FormSubmission {
        artifact_id: ArtifactId::new(ID),
        version: 1,
        values: vec![FormValue {
            key: "city".to_owned(),
            value: Cell::Text("Lisbon".to_owned()),
        }],
    };
    artifact(&mut app, ArtifactIntent::Submit(submission));
    assert!(app.work.draft_mut(ID).submitting());
    let effects = app.take_effects();
    let sent = effects.iter().find_map(|e| match e {
        Effect::Work(WorkEffect::SubmitForm { outgoing, .. }) => Some(&outgoing.submission),
        _ => None,
    });
    let form = sent
        .and_then(|s| s.form.as_ref())
        .unwrap_or_else(|| panic!("the form went as a form"));
    assert!(
        sent.is_some_and(|s| s.text.is_empty()),
        "the host renders no text of its own"
    );
    assert_eq!(form.artifact_id.as_str(), ID);
    assert_eq!(form.version, 1);
    assert!(
        matches!(&form.values[..], [v] if v.key == "city" && v.value == StoredCell::Text("Lisbon".to_owned()))
    );
    work_event(
        &mut app,
        WorkEvent::FormSent {
            artifact: ID.to_owned(),
            result: Ok(()),
        },
    );
    assert!(!app.work.draft_mut(ID).submitting());
}
