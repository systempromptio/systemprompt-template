//! Artifacts drawn inline in the transcript: the store's read, a later version
//! and a removal reach the artifact section as they reach the pane, a switch
//! of session resets it, and its presses open the pane, copy the shown rows
//! and send a form as core's typed submission.

use systemprompt_engine::store::Change;
use systemprompt_models::session::{
    Artifact, ArtifactBody, ArtifactId, Cell, FieldKind, FormField, TableColumn,
};
use systemprompt_ui_sections::artifact::{ArtifactIntent, Load, Submit, Value};
use systemprompt_ui_sections::row::RowRef;
use systemprompt_ui_views::frame::work::WorkSubject;

use super::super::artifact::dispatch_artifact;
use super::super::work::{WorkEffect, WorkEvent, follow, on_change, work_event};
use super::super::{Effect, LiveApp};
use super::session;
use super::work_pane::open_session;

const TABLE: &str = "art-regions";
const FORM: &str = "art-trip";

fn artifact(id: &str, version: u32, body: ArtifactBody) -> Artifact {
    Artifact {
        id: ArtifactId::new(id),
        session_id: session(3),
        message_id: None,
        title: id.to_owned(),
        version,
        body,
        created: 0,
        updated: 0,
    }
}

fn table() -> Artifact {
    let column = |key: &str, numeric| TableColumn {
        key: key.to_owned(),
        label: key.to_owned(),
        numeric,
    };
    artifact(
        TABLE,
        1,
        ArtifactBody::Table {
            columns: vec![column("region", false), column("revenue", true)],
            rows: vec![
                vec![Cell::Text("EU".to_owned()), Cell::Number(3.0)],
                vec![Cell::Text("US".to_owned()), Cell::Number(5.0)],
            ],
        },
    )
}

fn form() -> Artifact {
    artifact(
        FORM,
        1,
        ArtifactBody::Form {
            fields: vec![FormField {
                key: "city".to_owned(),
                label: "City".to_owned(),
                kind: FieldKind::Text,
                required: true,
                placeholder: None,
            }],
            submit_label: None,
        },
    )
}

fn held(app: &LiveApp, id: &str) -> bool {
    app.transcript
        .artifacts
        .get(&RowRef(id.to_owned()))
        .is_some_and(|a| a.body.is_some())
}

#[test]
fn the_store_read_reaches_the_section() {
    let mut app = open_session();
    work_event(
        &mut app,
        WorkEvent::Artifacts {
            session: session(3),
            result: Ok(vec![table()]),
        },
    );
    assert!(held(&app, TABLE));
    assert_eq!(app.transcript.artifacts.load, Load::Ready);
}

#[test]
fn a_later_version_and_a_removal_are_mirrored() {
    let mut app = open_session();
    on_change(&mut app, &Change::ArtifactUpdated(table()));
    assert!(held(&app, TABLE));
    work_event(
        &mut app,
        WorkEvent::ArtifactRemoved {
            session: session(3),
            artifact: TABLE.to_owned(),
        },
    );
    assert!(
        app.transcript
            .artifacts
            .get(&RowRef(TABLE.to_owned()))
            .is_none()
    );
}

#[test]
fn a_switch_of_session_resets_the_section() {
    let mut app = open_session();
    on_change(&mut app, &Change::ArtifactUpdated(table()));
    app.work.artifacts_for = None;
    follow(&mut app);
    assert_eq!(app.transcript.artifacts.count(), 0);
    assert_eq!(
        app.transcript.artifacts.conversation,
        Some(RowRef(session(3).to_string()))
    );
}

#[test]
fn open_in_pane_shows_the_artifact_subject() {
    let mut app = open_session();
    on_change(&mut app, &Change::ArtifactUpdated(table()));
    dispatch_artifact(
        &mut app,
        ArtifactIntent::OpenInPane(RowRef(TABLE.to_owned())),
    );
    assert!(matches!(
        app.work.pane.current(),
        Some(WorkSubject::Artifact { id, .. }) if id == TABLE
    ));
}

#[test]
fn copy_puts_the_shown_rows_on_the_clipboard() {
    let mut app = open_session();
    on_change(&mut app, &Change::ArtifactUpdated(table()));
    app.take_effects();
    dispatch_artifact(
        &mut app,
        ArtifactIntent::Filter {
            id: RowRef(TABLE.to_owned()),
            text: "eu".to_owned(),
        },
    );
    dispatch_artifact(&mut app, ArtifactIntent::Copy(RowRef(TABLE.to_owned())));
    let copied = app.take_effects().into_iter().find_map(|e| match e {
        Effect::Copy(text) => Some(text),
        _ => None,
    });
    let text = copied.unwrap_or_else(|| panic!("the table was copied"));
    assert!(text.starts_with("region\trevenue"));
    assert!(text.contains("EU"));
    assert!(!text.contains("US"));
}

#[test]
fn a_submitted_form_is_sent_and_marked_sent() {
    let mut app = open_session();
    on_change(&mut app, &Change::ArtifactUpdated(form()));
    app.take_effects();
    let id = RowRef(FORM.to_owned());
    dispatch_artifact(
        &mut app,
        ArtifactIntent::SetField {
            id: id.clone(),
            key: "city".to_owned(),
            value: Value::Text("Lisbon".to_owned()),
        },
    );
    dispatch_artifact(&mut app, ArtifactIntent::Submit(id.clone()));
    let sent = app.take_effects().into_iter().find_map(|e| match e {
        Effect::Work(WorkEffect::SubmitForm { outgoing, .. }) => outgoing.submission.form,
        _ => None,
    });
    let form = sent.unwrap_or_else(|| panic!("the form went as a form"));
    assert_eq!(form.artifact_id.as_str(), FORM);
    assert!(
        matches!(&form.values[..], [v] if v.key == "city" && v.value == Cell::Text("Lisbon".to_owned()))
    );
    work_event(
        &mut app,
        WorkEvent::FormSent {
            artifact: FORM.to_owned(),
            result: Ok(()),
        },
    );
    assert_eq!(
        app.transcript.artifacts.get(&id).map(|a| a.look.submit),
        Some(Submit::Sent)
    );
}
