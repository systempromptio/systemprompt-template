//! What a person does to one fact, sent to the service one change at a time.

use chrono::{Local, Utc};
use systemprompt_harness::client::screen::brain::BrainFailure;
use systemprompt_harness::members::brain::BrainService;
use systemprompt_identifiers::{BrainDisputeId, BrainFactId};
use systemprompt_ui_views::brain::{
    BrainIntent, BrainLayout, BrainTab, Dispute, DisputeReason, FactAction,
};
use systemprompt_ui_views::components::graph::GraphIntent;
use systemprompt_ui_views::drive::When;
use systemprompt_ui_views::transcript::RowRef;

use super::super::{Effect, LiveApp};
use super::brain::{BrainEffect, BrainEvent};
use super::brain_intents::{failure, open_fact, reload_facts};
const REMOVED_BY_HAND: &str = "Removed by a person from the Brain page";
const WHEN_FORMAT: &str = "%e %b %Y, %H:%M";

const fn reason_text(reason: DisputeReason) -> &'static str {
    match reason {
        DisputeReason::Wrong => "Disputed from the Brain page: it is wrong",
        DisputeReason::Outdated => "Disputed from the Brain page: it is out of date",
        DisputeReason::NotOurs => "Disputed from the Brain page: it is about someone else",
    }
}
fn act(app: &mut LiveApp, at: &RowRef, action: FactAction) {
    if app.brain.acting.is_some() {
        return;
    }
    let Some(id) = app.brain.fact_id(at) else {
        return;
    };
    app.brain.refused = None;
    app.brain.removing = None;
    app.brain.disputing = None;
    app.brain.acting = Some((id.clone(), action));
    app.push(Effect::Brain(BrainEffect::Act { id, action }));
}

fn toggle_pin(app: &mut LiveApp, at: &RowRef) {
    let pinned = app
        .brain
        .fact_id(at)
        .and_then(|id| app.brain.listing.fact(&id).map(|fact| fact.pinned));
    match pinned {
        Some(true) => act(app, at, FactAction::Unpin),
        Some(false) => act(app, at, FactAction::Pin),
        None => {},
    }
}
fn graph(app: &mut LiveApp, intent: GraphIntent) {
    let GraphIntent::Select(id) = intent else {
        return;
    };
    let at = RowRef(id);
    if app.brain.fact_id(&at).is_some() {
        open_fact(app, &at);
    }
}
fn remove(app: &mut LiveApp, at: &RowRef) {
    if app.brain.removing.as_ref() == Some(at) {
        act(app, at, FactAction::Retract);
    }
}

pub(super) fn intent(app: &mut LiveApp, intent: BrainIntent) {
    match intent {
        BrainIntent::Confirm(at) => act(app, &at, FactAction::Confirm),
        BrainIntent::TogglePin(at) => toggle_pin(app, &at),
        BrainIntent::AskRemove(at) => {
            app.brain.refused = None;
            app.brain.removing = Some(at);
        },
        BrainIntent::KeepFact => {
            app.brain.removing = None;
            app.brain.disputing = None;
        },
        BrainIntent::Remove(at) => remove(app, &at),
        BrainIntent::AskDispute(at) => {
            app.brain.refused = None;
            app.brain.removing = None;
            app.brain.disputing = Some(at);
        },
        BrainIntent::Dispute(at, reason) => act(app, &at, FactAction::Dispute(reason)),
        BrainIntent::Show(layout) => {
            app.brain.layout = layout;
            app.brain.tab = if layout == BrainLayout::Graph {
                BrainTab::Graph
            } else {
                BrainTab::Facts
            };
        },
        BrainIntent::Graph(intent) => graph(app, intent),
        _ => {},
    }
}
pub(super) fn acted(
    app: &mut LiveApp,
    id: BrainFactId,
    action: FactAction,
    result: Result<(), BrainFailure>,
) {
    if app.brain.acting.as_ref().is_some_and(|(at, _)| *at == id) {
        app.brain.acting = None;
    }
    match result {
        Ok(()) => {
            reload_facts(app);
            if app.brain.detail.as_ref().is_some_and(|d| d.id == id) {
                app.push(Effect::Brain(BrainEffect::Fact(id)));
            }
        },
        Err(failure) => app.brain.refused = Some((id, action, failure)),
    }
}

pub(super) fn disputed(
    app: &mut LiveApp,
    id: BrainFactId,
    reason: DisputeReason,
    result: Result<BrainDisputeId, BrainFailure>,
) {
    match result {
        Ok(dispute) => {
            let now = Utc::now();
            let statement = app
                .brain
                .listing
                .fact(&id)
                .map(|f| f.statement.clone())
                .unwrap_or_default();
            app.brain.opened.push(Dispute {
                id: RowRef(dispute.to_string()),
                fact: RowRef(id.as_str().to_owned()),
                statement,
                reason,
                when: When {
                    ago_ms: 0,
                    absolute: now.with_timezone(&Local).format(WHEN_FORMAT).to_string(),
                },
            });
            acted(app, id, FactAction::Dispute(reason), Ok(()));
        },
        Err(failure) => acted(app, id, FactAction::Dispute(reason), Err(failure)),
    }
}

pub(super) async fn run(service: &BrainService, id: BrainFactId, action: FactAction) -> BrainEvent {
    let result = match action {
        FactAction::Dispute(reason) => {
            let result = service.dispute(&id, reason_text(reason)).await;
            return BrainEvent::Disputed {
                result: result.map_err(|e| failure(&e)),
                id,
                reason,
            };
        },
        FactAction::Confirm => service.confirm(&id).await,
        FactAction::Retract => service.retract(&id, REMOVED_BY_HAND).await,
        FactAction::Pin => service.pin(&id).await,
        FactAction::Unpin => service.unpin(&id).await,
    };
    BrainEvent::Acted {
        result: result.map(|_| ()).map_err(|e| failure(&e)),
        id,
        action,
    }
}
