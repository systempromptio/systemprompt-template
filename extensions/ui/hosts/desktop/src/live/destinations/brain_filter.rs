//! The Brain list's filters: the search field (core's ranked search for
//! words, the subject filter for kind:id), the status chips and Load more.

use systemprompt_harness::client::screen::brain::{FactFilter, Load};
use systemprompt_models::brain::FactStatus;
use systemprompt_ui_views::transcript::RowRef;

use super::super::{Effect, LiveApp};
use super::brain::{BrainEffect, SearchState};
use super::brain_graph::mark_matches;
use super::brain_intents::reload_facts;

pub(super) fn refilter(app: &mut LiveApp, filter: FactFilter) {
    let changed = app.brain.listing.set_filter(filter);
    if app.brain.searched.is_some() {
        search(app);
    } else if changed {
        reload_facts(app);
    }
}

fn by_subject(app: &mut LiveApp, text: &str) {
    let mut filter = app.brain.listing.filter.clone();
    match FactFilter::parse_subject(text) {
        Ok(subject) => {
            filter.subject = subject;
            filter.kind = None;
            app.brain.invalid_search = None;
            app.brain.searched = None;
            if app.brain.listing.set_filter(filter) {
                reload_facts(app);
            }
        },
        Err(error) => app.brain.invalid_search = Some(error.to_string()),
    }
}

pub(super) fn search(app: &mut LiveApp) {
    let text = app.brain.search.text.trim().to_owned();
    mark_matches(app);
    if text.contains(':') {
        by_subject(app, &text);
        return;
    }
    app.brain.invalid_search = None;
    if text.is_empty() {
        let had = app.brain.searched.take().is_some();
        let mut filter = app.brain.listing.filter.clone();
        let cleared = filter.subject.take().is_some();
        if app.brain.listing.set_filter(filter) || had || cleared {
            reload_facts(app);
        }
        return;
    }
    let generation = app.brain.searched.as_ref().map_or(0, |s| s.generation) + 1;
    app.brain.searched = Some(SearchState {
        generation,
        hits: Load::Loading,
    });
    let filter = app.brain.listing.filter.clone();
    app.push(Effect::Brain(BrainEffect::Search {
        generation,
        query: text,
        filter,
    }));
}

pub(super) fn toggle(app: &mut LiveApp, at: &RowRef) {
    let mut filter = app.brain.listing.filter.clone();
    let picked = FactStatus::ALL.into_iter().find(|s| s.as_str() == at.0);
    let only = picked.filter(|s| filter.statuses.as_slice() != [*s]);
    filter.statuses = only.into_iter().collect();
    refilter(app, filter);
}

pub(super) fn more(app: &mut LiveApp) {
    let Some(after) = app.brain.listing.next.clone() else {
        return;
    };
    let generation = app.brain.listing.begin(true);
    let filter = app.brain.listing.filter.clone();
    app.push(Effect::Brain(BrainEffect::Facts {
        generation,
        filter,
        after: Some(after),
    }));
}
