//! A live step's outcome taken into the section: the manifest read, the
//! declare and consent answers, a refreshed body held on the window's clock,
//! and an action that ran or was refused.

use systemprompt_artifact_wire::KeptArtifact;
use systemprompt_ui_sections::artifact::{ArtifactAnswer, Stamp, answer};
use systemprompt_ui_sections::row::RowRef;

use super::super::super::{Effect, LiveApp};
use super::super::port::Port;
use super::live::{LiveJob, LiveOutcome, LiveStep};
use super::requests::live_refused;
use super::{Fresh, KeptEffect, convert, now_ms, source};

const MS: i64 = 1000;

fn stamp(at_ms: i64) -> Stamp {
    let shown = chrono::DateTime::from_timestamp_millis(at_ms)
        .map(|t| t.with_timezone(&chrono::Local).format("%H:%M").to_string())
        .unwrap_or_default();
    Stamp { at_ms, shown }
}

fn island(app: &LiveApp, document: &str) -> Option<KeptArtifact> {
    app.kept.islands.get(document).cloned()
}

pub(super) fn live(app: &mut LiveApp, row: RowRef, document: &str, outcome: LiveOutcome) {
    match outcome {
        LiveOutcome::Read { view, permissions } => {
            let Some(island) = island(app, document) else {
                return;
            };
            let src = source::source(&island, Some(&view), permissions.as_deref());
            let consent = source::consent(src.as_ref(), permissions.as_deref());
            let actions = source::actions(&island, Some(&view), permissions.as_deref());
            answer(
                &mut Port(app),
                ArtifactAnswer::LiveRead {
                    id: row,
                    source: src,
                    consent,
                    actions,
                },
            );
        },
        LiveOutcome::Declared => {
            answer(&mut Port(app), ArtifactAnswer::Declared(row.clone()));
            let job = LiveJob {
                row,
                document: document.to_owned(),
                context: super::requests::chat_context(app),
                context_name: super::requests::context_name(app),
                step: LiveStep::Read,
            };
            app.push(Effect::Kept(super::KeptFx(KeptEffect::Live(Box::new(job)))));
        },
        LiveOutcome::Consented(granted) => {
            answer(
                &mut Port(app),
                ArtifactAnswer::Consented { id: row, granted },
            );
        },
        LiveOutcome::Refreshed { body, missing } => refreshed(app, row, document, &body, missing),
        LiveOutcome::Ran(action) => {
            super::dock::settle(app, &row);
            answer(
                &mut Port(app),
                ArtifactAnswer::ActionRan {
                    id: row.clone(),
                    action,
                },
            );
        },
        LiveOutcome::Refused(refusal) => {
            super::dock::settle(app, &row);
            live_refused(app, row, refusal);
        },
        LiveOutcome::Unrefreshed => answer(&mut Port(app), ArtifactAnswer::Aged(row)),
    }
}

fn refreshed(
    app: &mut LiveApp,
    row: RowRef,
    document: &str,
    wire: &systemprompt_artifact_wire::Body,
    missing: Vec<String>,
) {
    let at = now_ms();
    let body = convert::wire_body(wire);
    let stamp = stamp(at);
    app.kept.live.insert(
        document.to_owned(),
        Fresh {
            body: body.clone(),
            stamp: stamp.clone(),
        },
    );
    let max_age = island(app, document)
        .and_then(|i| i.binding)
        .and_then(|b| b.freshness.max_age_seconds);
    if let Some(seconds) = max_age {
        app.kept.aging.retain(|(r, _)| r != &row);
        app.kept
            .aging
            .push((row.clone(), at + i64::from(seconds) * MS));
        app.push(Effect::Kept(super::KeptFx(KeptEffect::Wake(
            u64::from(seconds) * 1000,
        ))));
    }
    answer(
        &mut Port(app),
        ArtifactAnswer::Refreshed {
            id: row,
            body,
            stamp,
            missing,
        },
    );
}
