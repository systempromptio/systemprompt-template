//! Inline artifact edits on the desktop: an edit is written to the store from
//! the version it started at, a landed write is held and told to the agent, a
//! stale write puts the old body back and reads the store again, and kinds
//! the store cannot hold are withheld.

use systemprompt_engine::store::Change;
use systemprompt_models::session::{
    Artifact, ArtifactBody, ArtifactId, Cell, FieldKind, FormField, ListItem, TableColumn,
};
use systemprompt_ui_sections::artifact::{self as section, ArtifactIntent, EditOp};
use systemprompt_ui_sections::row::RowRef;

use super::super::artifact::dispatch_artifact;
use super::super::work::{WorkEffect, WorkEvent, on_change, work_event};
use super::super::{Effect, LiveApp};
use super::session;
use super::work_pane::open_session;

const LIST: &str = "art-todo";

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

fn list(version: u32, done: bool) -> Artifact {
    artifact(
        LIST,
        version,
        ArtifactBody::List {
            items: vec![ListItem {
                title: "Book flights".to_owned(),
                detail: None,
                done: Some(done),
            }],
        },
    )
}

fn row() -> RowRef {
    RowRef(LIST.to_owned())
}

fn shown(app: &LiveApp) -> Option<section::ArtifactBody> {
    app.transcript
        .artifacts
        .get(&row())
        .and_then(|a| a.body.clone())
}

fn ticked(app: &LiveApp) -> Option<bool> {
    match shown(app) {
        Some(section::ArtifactBody::List { items }) => items.first().and_then(|i| i.done),
        _ => None,
    }
}

fn tick(app: &mut LiveApp) -> Vec<Effect> {
    on_change(app, &Change::ArtifactUpdated(list(1, false)));
    app.take_effects();
    dispatch_artifact(
        app,
        ArtifactIntent::Edit {
            id: row(),
            op: EditOp::Tick {
                index: 0,
                done: true,
            },
        },
    );
    app.take_effects()
}

#[test]
fn an_edit_is_written_from_the_version_it_started_at() {
    let mut app = open_session();
    let effects = tick(&mut app);
    let write = effects.into_iter().find_map(|e| match e {
        Effect::Work(WorkEffect::WriteArtifact {
            id,
            base_version,
            body,
            ..
        }) => Some((id, base_version, body)),
        _ => None,
    });
    let (id, base, body) = write.unwrap_or_else(|| panic!("the edit was written"));
    assert_eq!((id.as_str(), base), (LIST, 1));
    assert!(matches!(body, ArtifactBody::List { items } if items[0].done == Some(true)));
    assert_eq!(ticked(&app), Some(true));
}

#[test]
fn a_landed_write_is_held_and_told_to_the_agent() {
    let mut app = open_session();
    tick(&mut app);
    work_event(
        &mut app,
        WorkEvent::ArtifactWritten {
            artifact: LIST.to_owned(),
            result: Ok(list(2, true)),
        },
    );
    assert_eq!(app.work.artifacts.get(LIST).map(|v| v.version), Some(2));
    assert_eq!(
        app.transcript.artifacts.get(&row()).map(|a| a.version),
        Some(2)
    );
    let told = app.take_effects().into_iter().find_map(|e| match e {
        Effect::Work(WorkEffect::TellAgent { outgoing, .. }) => Some(outgoing.submission),
        _ => None,
    });
    let told = told.unwrap_or_else(|| panic!("the agent was told"));
    assert!(told.form.is_none());
    assert!(told.text.contains("Book flights"));
}

#[test]
fn a_stale_write_puts_the_old_body_back_and_reads_again() {
    let mut app = open_session();
    tick(&mut app);
    work_event(
        &mut app,
        WorkEvent::ArtifactWritten {
            artifact: LIST.to_owned(),
            result: Err(super::super::work::effects::WriteFault::Stale { current: 4 }),
        },
    );
    assert_eq!(ticked(&app), Some(false));
    let effects = app.take_effects();
    assert!(
        effects
            .iter()
            .any(|e| matches!(e, Effect::Work(WorkEffect::LoadArtifacts(_))))
    );
    let look = app
        .transcript
        .artifacts
        .get(&row())
        .map(|a| a.look.edit.clone());
    assert_eq!(look.and_then(|e| e.stale_at), Some(4));
}

#[test]
fn any_other_failure_is_unwritable() {
    let mut app = open_session();
    tick(&mut app);
    work_event(
        &mut app,
        WorkEvent::ArtifactWritten {
            artifact: LIST.to_owned(),
            result: Err(super::super::work::effects::WriteFault::Other),
        },
    );
    assert_eq!(ticked(&app), Some(false));
    let refused = app
        .transcript
        .artifacts
        .get(&row())
        .and_then(|a| a.look.edit.refused);
    assert_eq!(
        refused,
        Some(systemprompt_ui_sections::artifact::ArtifactProblem::Unwritable)
    );
}

#[test]
fn told_true_clears_saved_and_false_is_untold() {
    let mut app = open_session();
    tick(&mut app);
    work_event(
        &mut app,
        WorkEvent::ArtifactWritten {
            artifact: LIST.to_owned(),
            result: Ok(list(2, true)),
        },
    );
    let edit = |app: &LiveApp| {
        app.transcript
            .artifacts
            .get(&row())
            .map(|a| a.look.edit.clone())
    };
    assert!(edit(&app).is_some_and(|e| e.saved));
    work_event(
        &mut app,
        WorkEvent::Told {
            artifact: LIST.to_owned(),
            result: Ok(()),
        },
    );
    assert!(edit(&app).is_some_and(|e| !e.saved && e.refused.is_none()));
    work_event(
        &mut app,
        WorkEvent::Told {
            artifact: LIST.to_owned(),
            result: Err(super::super::error::LiveError::NoProject),
        },
    );
    assert_eq!(
        edit(&app).and_then(|e| e.refused),
        Some(systemprompt_ui_sections::artifact::ArtifactProblem::Untold)
    );
}

#[test]
fn a_kind_the_store_cannot_hold_is_withheld() {
    let mut app = open_session();
    on_change(&mut app, &Change::ArtifactUpdated(list(1, false)));
    app.take_effects();
    super::super::artifact::write::write(
        &mut app,
        row(),
        1,
        None,
        &section::ArtifactBody::Metrics { tiles: Vec::new() },
    );
    assert!(
        !app.take_effects()
            .iter()
            .any(|e| matches!(e, Effect::Work(WorkEffect::WriteArtifact { .. })))
    );
}

#[test]
fn the_pane_form_is_not_stale_after_an_inline_edit() {
    let mut app = open_session();
    tick(&mut app);
    work_event(
        &mut app,
        WorkEvent::ArtifactWritten {
            artifact: LIST.to_owned(),
            result: Ok(list(2, true)),
        },
    );
    let form = artifact(
        LIST,
        2,
        ArtifactBody::Form {
            fields: vec![FormField {
                key: "city".to_owned(),
                label: "City".to_owned(),
                kind: FieldKind::Text,
                required: false,
                placeholder: None,
            }],
            submit_label: None,
        },
    );
    on_change(&mut app, &Change::ArtifactUpdated(form));
    app.take_effects();
    dispatch_artifact(&mut app, ArtifactIntent::Submit(row()));
    assert!(
        app.take_effects()
            .iter()
            .any(|e| matches!(e, Effect::Work(WorkEffect::SubmitForm { .. })))
    );
}

#[test]
fn the_way_back_round_trips_the_five_stored_kinds() {
    let column = TableColumn {
        key: "n".to_owned(),
        label: "N".to_owned(),
        numeric: true,
    };
    let bodies = [
        ArtifactBody::Text {
            markdown: "# Plan".to_owned(),
        },
        ArtifactBody::Table {
            columns: vec![column],
            rows: vec![vec![Cell::Number(2.0)], vec![Cell::Empty]],
        },
        list(1, true).body,
        ArtifactBody::Chart {
            kind: systemprompt_models::session::ChartKind::Bar,
            x_label: None,
            y_label: Some("y".to_owned()),
            series: Vec::new(),
        },
        ArtifactBody::Form {
            fields: Vec::new(),
            submit_label: Some("Go".to_owned()),
        },
    ];
    for stored in bodies {
        let section = super::super::artifact::convert::body(&stored);
        assert_eq!(super::super::artifact::back::body(&section), Some(stored));
    }
}
