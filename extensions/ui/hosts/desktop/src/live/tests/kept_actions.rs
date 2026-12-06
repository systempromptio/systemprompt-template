//! An allowed action sends exactly what its dock row showed, and nothing when
//! the kept copy changed between the ask and Allow; a run that lands asks for
//! no refresh; the dock row shows each input value as JSON text.

use serde_json::json;
use systemprompt_artifact_wire::{self as wire, Action, ActionRun, KeptArtifact};
use systemprompt_ui_sections::artifact::{ActionKind, ArtifactIntent};
use systemprompt_ui_sections::row::RowRef;
use systemprompt_ui_views::docks::DockIntent;

use super::super::artifact::dispatch_artifact;
use super::super::artifact::kept::live::{LiveOutcome, LiveStep};
use super::super::artifact::kept::source::actions;
use super::super::artifact::kept::{KeptEffect, KeptFx, KeptHeard, dock_call, on_event};
use super::super::{Effect, LiveApp, intents};
use super::kept_host::{kept_app, row, tool_action};

fn island(input: serde_json::Value) -> KeptArtifact {
    KeptArtifact {
        actions: vec![Action {
            id: "close".to_owned(),
            label: "Close deal".to_owned(),
            run: ActionRun::Tool {
                server: "systemprompt".to_owned(),
                tool: "crm_close_deal".to_owned(),
                input,
            },
            confirm: true,
        }],
        ..KeptArtifact::new(
            "Notes",
            wire::Body::Text {
                markdown: "hi".to_owned(),
            },
        )
    }
}

fn asked() -> (LiveApp, String) {
    let mut app = kept_app();
    app.kept
        .islands
        .insert("doc-1".to_owned(), island(json!({ "deal": 42 })));
    if let Some(art) = app.transcript.artifacts.items.get_mut(&row()) {
        art.look.kept.live.actions = vec![tool_action()];
    }
    dispatch_artifact(
        &mut app,
        ArtifactIntent::RunAction {
            id: row(),
            action: "close".to_owned(),
        },
    );
    app.take_effects();
    let call = dock_call(&row(), "close");
    assert!(app.dock.artifact_action(&call).is_some());
    (app, call)
}

fn sent(app: &mut LiveApp) -> Vec<LiveStep> {
    app.take_effects()
        .into_iter()
        .filter_map(|e| match e {
            Effect::Kept(KeptFx(KeptEffect::Live(job))) => Some(job.step),
            _ => None,
        })
        .collect()
}

#[test]
fn allow_sends_exactly_what_the_row_showed() {
    let (mut app, call) = asked();
    intents::dock(&mut app, DockIntent::Approve(RowRef(call)));
    let steps = sent(&mut app);
    assert!(matches!(
        steps.as_slice(),
        [LiveStep::Action { server, tool, input, .. }]
            if server == "systemprompt" && tool == "crm_close_deal" && *input == json!({ "deal": 42 })
    ));
}

#[test]
fn an_island_replaced_after_the_ask_sends_nothing_and_the_row_asks_again() {
    let (mut app, call) = asked();
    app.kept
        .islands
        .insert("doc-1".to_owned(), island(json!({ "deal": 43 })));
    intents::dock(&mut app, DockIntent::Approve(RowRef(call.clone())));
    assert_eq!(sent(&mut app).len(), 0);
    let entry = app.dock.artifact_action(&call).cloned();
    assert!(entry.as_ref().is_some_and(|e| !e.sending));
    assert!(entry.and_then(|e| e.refused).is_some_and(|r| !r.is_empty()));
    let live = app
        .transcript
        .artifacts
        .items
        .get(&row())
        .map(|a| a.look.kept.live.clone());
    assert!(live.is_some_and(|l| l.running.is_none() && l.asking.as_deref() == Some("close")));
}

#[test]
fn a_run_that_lands_asks_for_no_refresh() {
    let (mut app, call) = asked();
    intents::dock(&mut app, DockIntent::Approve(RowRef(call.clone())));
    app.take_effects();
    on_event(
        &mut app,
        KeptHeard::Live {
            row: row(),
            document: "doc-1".to_owned(),
            outcome: LiveOutcome::Ran("close".to_owned()),
            made_context: None,
        },
    );
    assert_eq!(sent(&mut app).len(), 0);
    assert!(app.dock.artifact_action(&call).is_none());
}

fn summary(input: serde_json::Value) -> Vec<(String, String)> {
    match actions(&island(input), None, None)
        .first()
        .map(|a| a.kind.clone())
    {
        Some(ActionKind::Tool { summary, .. }) => summary,
        _ => Vec::new(),
    }
}

#[test]
fn a_value_with_a_newline_shows_escaped_on_one_line() {
    assert_eq!(
        summary(json!({ "note": "a\nb" })),
        vec![("note".to_owned(), r#""a\nb""#.to_owned())]
    );
}

#[test]
fn an_input_that_is_not_an_object_is_one_unnamed_line() {
    assert_eq!(
        summary(json!("close it")),
        vec![(String::new(), r#""close it""#.to_owned())]
    );
}
