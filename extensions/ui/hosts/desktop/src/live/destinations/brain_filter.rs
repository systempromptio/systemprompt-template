//! The Brain list's filters: the search field, the status chips and Load more.

use systemprompt_harness::client::screen::brain::FactFilter;
use systemprompt_models::brain::FactStatus;
use systemprompt_ui_views::transcript::RowRef;

use super::super::{Effect, LiveApp};
use super::brain::BrainEffect;
use super::brain_intents::reload_facts;
pub(super) fn refilter(app: &mut LiveApp, filter: FactFilter) {
    if app.brain.listing.set_filter(filter) {
        reload_facts(app);
    }
}

pub(super) fn search(app: &mut LiveApp) {
    let text = app.brain.search.text.clone();
    let mut filter = app.brain.listing.filter.clone();
    let parsed = if text.contains(':') {
        FactFilter::parse_subject(&text).map(|subject| {
            filter.subject = subject;
            filter.kind = None;
        })
    } else {
        FactFilter::parse_kind(&text).map(|kind| {
            filter.kind = kind;
            filter.subject = None;
        })
    };
    match parsed {
        Ok(()) => {
            app.brain.invalid_search = None;
            refilter(app, filter);
        },
        Err(error) => app.brain.invalid_search = Some(error.to_string()),
    }
}

pub(super) fn toggle(app: &mut LiveApp, at: &RowRef) {
    let Some(status) = FactStatus::ALL.into_iter().find(|s| s.as_str() == at.0) else {
        return;
    };
    let mut filter = app.brain.listing.filter.clone();
    filter.toggle_status(status);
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
