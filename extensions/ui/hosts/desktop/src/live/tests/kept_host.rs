//! Kept artifacts in the window: the record is read before the first listing,
//! a landed Keep is recorded and reaches the section, a pin is saved, an
//! action's ask lands in the conversation's dock outside the block and Deny
//! clears it, and a prompt action is a plain chat message.

use systemprompt_artifact_wire::{self as wire, KeptArtifact};
use systemprompt_engine::store::Change;
use systemprompt_models::session::{Artifact, ArtifactBody, ArtifactId};
use systemprompt_ui_sections::artifact::{ActionKind, ArtifactRequest, KeepPhase, LiveAction};
use systemprompt_ui_sections::row::RowRef;
use systemprompt_ui_views::docks::DockIntent;

use super::super::artifact::kept::keep::Landed;
use super::super::artifact::kept::record::KeptBook;
use super::super::artifact::kept::{KeptEffect, KeptFx, KeptHeard, dock_call, on_event, request};
use super::super::work::on_change;
use super::super::{Effect, LiveApp, intents};
use super::session;
use super::work_pane::open_session;

const ART: &str = "art-notes";

fn with_artifact() -> LiveApp {
    let mut app = open_session();
    on_change(
        &mut app,
        &Change::ArtifactUpdated(Artifact {
            id: ArtifactId::new(ART),
            session_id: session(3),
            message_id: None,
            title: "Notes".to_owned(),
            version: 1,
            body: ArtifactBody::Text {
                markdown: "hi".to_owned(),
            },
            created: 0,
            updated: 0,
        }),
    );
    app.take_effects();
    app
}

pub(super) fn row() -> RowRef {
    RowRef(ART.to_owned())
}

fn landed() -> Landed {
    Landed {
        document: "doc-1".to_owned(),
        revision: "rev-1".to_owned(),
        folder: Some("f".to_owned()),
        context: Some("ctx".to_owned()),
        island: KeptArtifact {
            provenance: Some(wire::Provenance {
                session_id: session(3).to_string(),
                artifact_id: ART.to_owned(),
                version: 1,
            }),
            ..KeptArtifact::new(
                "Notes",
                wire::Body::Text {
                    markdown: "hi".to_owned(),
                },
            )
        },
        declared: false,
    }
}

pub(super) fn kept_app() -> LiveApp {
    let mut app = with_artifact();
    on_event(&mut app, KeptHeard::Book(KeptBook::default()));
    on_event(
        &mut app,
        KeptHeard::Kept {
            row: row(),
            session: session(3).to_string(),
            write_version: None,
            result: Ok(Box::new(landed())),
        },
    );
    app
}

#[test]
fn the_record_is_read_before_the_first_listing() {
    let mut app = with_artifact();
    request(
        &mut app,
        ArtifactRequest::ReadKept(RowRef(session(3).to_string())),
    );
    let effects = app.take_effects();
    assert!(
        effects
            .iter()
            .any(|e| matches!(e, Effect::Kept(KeptFx(KeptEffect::LoadBook))))
    );
    on_event(&mut app, KeptHeard::Book(KeptBook::default()));
    let effects = app.take_effects();
    assert!(
        effects
            .iter()
            .any(|e| matches!(e, Effect::Kept(KeptFx(KeptEffect::List(_)))))
    );
}

#[test]
fn a_landed_keep_is_recorded_and_reaches_the_section() {
    let app = kept_app();
    let chat = app
        .kept
        .book
        .chat(session(3).as_ref())
        .cloned()
        .unwrap_or_default();
    assert_eq!(chat.context.as_deref(), Some("ctx"));
    assert_eq!(
        chat.by_artifact(ART).map(|r| r.document.as_str()),
        Some("doc-1")
    );
    let phase = app
        .transcript
        .artifacts
        .get(&row())
        .map(|a| a.look.kept.phase.clone());
    assert!(matches!(phase, Some(KeepPhase::Kept(ref k)) if k.document == "doc-1"));
}

#[test]
fn a_pin_is_saved_to_the_record() {
    let mut app = kept_app();
    app.take_effects();
    request(
        &mut app,
        ArtifactRequest::Pin {
            id: row(),
            pinned: true,
        },
    );
    let chat = app
        .kept
        .book
        .chat(session(3).as_ref())
        .cloned()
        .unwrap_or_default();
    assert!(chat.by_document("doc-1").is_some_and(|r| r.pinned));
    assert!(
        app.take_effects()
            .iter()
            .any(|e| matches!(e, Effect::Kept(KeptFx(KeptEffect::Save(_)))))
    );
}

pub(super) fn tool_action() -> LiveAction {
    LiveAction {
        id: "close".to_owned(),
        label: "Close deal".to_owned(),
        kind: ActionKind::Tool {
            server: "systemprompt".to_owned(),
            server_name: "systemprompt.io".to_owned(),
            tool: "crm_close_deal".to_owned(),
            summary: vec![("deal".to_owned(), "42".to_owned())],
            input: r#"{"deal":42}"#.to_owned(),
        },
    }
}

#[test]
fn an_action_asks_in_the_dock_and_deny_clears_it() {
    let mut app = kept_app();
    request(
        &mut app,
        ArtifactRequest::AskAction {
            id: row(),
            title: "Notes".to_owned(),
            action: tool_action(),
        },
    );
    let call = dock_call(&row(), "close");
    assert!(app.dock.artifact_action(&call).is_some());
    assert!(app.transcript.rows.rows.iter().all(|r| r.key != call));
    intents::dock(
        &mut app,
        DockIntent::Deny {
            row: RowRef(call.clone()),
            feedback: None,
        },
    );
    assert!(app.dock.artifact_action(&call).is_none());
    assert!(
        app.take_effects()
            .iter()
            .all(|e| !matches!(e, Effect::Kept(KeptFx(KeptEffect::Live(_)))))
    );
}

#[test]
fn a_prompt_action_is_a_chat_message() {
    let mut app = kept_app();
    app.take_effects();
    request(
        &mut app,
        ArtifactRequest::Prompt {
            id: row(),
            text: "Summarise this".to_owned(),
        },
    );
    let sent = app.take_effects().into_iter().find_map(|e| match e {
        Effect::Send { outgoing, .. } => Some(outgoing.submission.text),
        _ => None,
    });
    assert_eq!(sent.as_deref(), Some("Summarise this"));
}
