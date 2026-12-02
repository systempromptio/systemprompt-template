//! What a person does to one fact from its card, and how the centre lays
//! the facts out:
//!
//! Confirm, Pin and Remove sent to the brain extension's service one at a
//! time and drawn in flight until the instance answers, Remove only once its
//! card has asked, the instance's answer taken in (the facts read again, or
//! the refusal kept for the card), the centre's switch between cards and the
//! graph, and a fact opened from its node.

use systemprompt_harness::client::screen::brain::BrainFailure;
use systemprompt_harness::members::brain::BrainService;
use systemprompt_identifiers::BrainFactId;
use systemprompt_ui_views::brain::{BrainIntent, FactAction};
use systemprompt_ui_views::components::graph::GraphIntent;
use systemprompt_ui_views::transcript::RowRef;

use super::super::{Effect, LiveApp};
use super::brain::{BrainEffect, BrainEvent};
use super::brain_intents::{failure, open_fact, reload_facts};

// Why: the reason the instance records on a fact removed from its card.
const REMOVED_BY_HAND: &str = "Removed by a person from the Brain page";

// Why: one change on a fact at a time: the card draws it in flight and
// holds its other buttons until the instance answers.
fn act(app: &mut LiveApp, at: &RowRef, action: FactAction) {
    if app.brain.acting.is_some() {
        return;
    }
    let Some(id) = app.brain.fact_id(at) else {
        return;
    };
    app.brain.refused = None;
    app.brain.removing = None;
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

// Why: a node of the graph is a fact by its id, or a subject or topic the
// graph named itself; only a fact opens. The graph has already written its
// own pan, zoom and selection through its lens.
fn graph(app: &mut LiveApp, intent: GraphIntent) {
    let GraphIntent::Select(id) = intent else {
        return;
    };
    let at = RowRef(id);
    if app.brain.fact_id(&at).is_some() {
        open_fact(app, &at);
    }
}

// Why: Remove is sent only for the fact whose card has asked, so no key,
// palette entry or stale press retires a fact unasked.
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
        BrainIntent::KeepFact => app.brain.removing = None,
        BrainIntent::Remove(at) => remove(app, &at),
        BrainIntent::Show(layout) => app.brain.layout = layout,
        BrainIntent::Graph(intent) => graph(app, intent),
        _ => {},
    }
}

// Why: the fact changed on the instance, so the list is read again rather
// than waiting on the feed, and the open fact with it; a refusal is kept
// for the card to draw.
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

pub(super) async fn run(service: &BrainService, id: BrainFactId, action: FactAction) -> BrainEvent {
    let result = match action {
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
