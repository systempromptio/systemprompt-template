//! The Brain's read views: asked for when the page opens or the feed moves,
//! and settled as each answer arrives.

use systemprompt_device_members::brain::GraphQuery;
use systemprompt_harness::client::screen::brain::{BrainFailure, Load};
use systemprompt_models::brain::client::FactPage;
use systemprompt_models::brain::views::RecallPage;
use systemprompt_ui_views::brain::{BrainTab, RecallAudience};

use super::super::{Effect, LiveApp};
use super::brain::{BrainEffect, BrainEvent};
use super::brain_graph::{graph_query, mark_matches};

pub(super) fn read_views(app: &mut LiveApp) {
    refresh_views(app, true);
}

pub(super) fn refresh_views(app: &mut LiveApp, all: bool) {
    let reads = &mut app.brain.reads;
    if all || !matches!(reads.kinds, Load::Ready(_)) {
        reads.kinds = Load::Loading;
        reads.topics = Load::Loading;
        app.push(Effect::Brain(BrainEffect::Kinds));
        app.push(Effect::Brain(BrainEffect::Topics));
    }
    app.push(Effect::Brain(BrainEffect::Overview));
    app.push(Effect::Brain(BrainEffect::Disputes));
    read_tab(app);
}

pub(super) fn read_recalls(app: &mut LiveApp, after: Option<String>) {
    let mine = app.brain.audience == RecallAudience::Mine || !app.brain.admin();
    if after.is_none() {
        app.brain.reads.recalls = Load::Loading;
        app.brain.reads.recalls_next = None;
        app.brain.reads.recalls_asked += 1;
    }
    let generation = app.brain.reads.recalls_asked;
    app.push(Effect::Brain(BrainEffect::Recalls {
        generation,
        mine,
        after,
    }));
}

pub(super) fn read_graph(app: &mut LiveApp) {
    let query = graph_query(&app.brain, None);
    ask_graph(app, query);
}

pub(super) fn ask_graph(app: &mut LiveApp, query: GraphQuery) {
    app.brain.reads.graph = Load::Loading;
    app.brain.reads.graph_asked += 1;
    let generation = app.brain.reads.graph_asked;
    app.push(Effect::Brain(BrainEffect::Graph {
        generation,
        query: Box::new(query),
    }));
}

pub(super) fn read_tab(app: &mut LiveApp) {
    match app.brain.tab {
        BrainTab::Activity => read_recalls(app, None),
        BrainTab::Graph => read_graph(app),
        BrainTab::Taxonomy => {
            if app.brain.reads.graph.ready().is_none() {
                read_graph(app);
            }
        },
        BrainTab::Overview | BrainTab::Facts | BrainTab::Review => {},
    }
}

fn recalled(app: &mut LiveApp, appending: bool, result: Result<RecallPage, BrainFailure>) {
    let reads = &mut app.brain.reads;
    match result {
        Ok(page) => {
            reads.recalls_next = page.next;
            match (&mut reads.recalls, appending) {
                (Load::Ready(held), true) => held.extend(page.recalls),
                _ => reads.recalls = Load::Ready(page.recalls),
            }
        },
        Err(failure) if !appending => reads.recalls = Load::Failed(failure),
        Err(_) => reads.recalls_next = None,
    }
}

pub(super) fn heard(app: &mut LiveApp, event: BrainEvent) {
    match event {
        BrainEvent::Overview(result) => app.brain.reads.overview = Load::settle(*result),
        BrainEvent::Kinds(result) => app.brain.reads.kinds = Load::settle(result),
        BrainEvent::Topics(result) => app.brain.reads.topics = Load::settle(result),
        BrainEvent::Searched { generation, result } => {
            let result = result.map(|r| {
                for hit in &r.facts {
                    app.brain
                        .governs
                        .insert(hit.fact.id.clone(), hit.can_govern);
                }
                FactPage {
                    facts: r.facts.into_iter().map(|h| h.fact).collect(),
                    next: None,
                }
            });
            if let Some(search) = app
                .brain
                .searched
                .as_mut()
                .filter(|s| s.generation == generation)
            {
                search.hits = Load::settle(result.map(|r| r.facts));
            }
        },
        BrainEvent::Recalls {
            generation,
            appending,
            result,
        } => {
            if generation == app.brain.reads.recalls_asked {
                recalled(app, appending, result);
            }
        },
        BrainEvent::Recall { id, result } => {
            if let Some((_, load)) = app.brain.reads.recall.as_mut().filter(|(at, _)| *at == id) {
                *load = Load::settle(*result);
            }
        },
        BrainEvent::Graph { generation, result } => {
            if generation == app.brain.reads.graph_asked {
                app.brain.reads.graph = Load::settle(*result);
                mark_matches(app);
            }
        },
        BrainEvent::Subject { subject, result } => {
            let page = result.map(|p| app.brain.heard_page(p));
            if let Some(open) = app
                .brain
                .reads
                .subject
                .as_mut()
                .filter(|s| s.subject == subject)
            {
                open.facts = Load::settle(page.map(|p| p.facts));
            }
        },
        BrainEvent::Disputes(result) => {
            app.brain.reads.disputes = Load::settle(result.map(|page| page.disputes));
        },
        other => super::brain_edit::heard(app, other),
    }
}
