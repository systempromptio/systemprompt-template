//! The Brain page's presses and effects:
//!
//! a fact pushed on the working pane or closed, a proposal accepted or
//! rejected, the filters, search, Load more and Retry applied to the live
//! state, and each effect carried out on the brain extension's service. What
//! a card does to its fact, and the centre's layout and graph, are
//! [`super::brain_actions`].

use systemprompt_harness::client::screen::brain::{
    BrainFailure, Decision, FactDetail, FactFilter, Load,
};
use systemprompt_harness::members::brain::{
    BrainError, BrainFeed, BrainService, BrainStatus, FactQuery,
};
use systemprompt_models::brain::FactStatus;
use systemprompt_ui_views::brain::BrainIntent;
use systemprompt_ui_views::components::theme::rune::TextEdit;
use systemprompt_ui_views::frame::work::{WorkIntent, WorkSubject};
use systemprompt_ui_views::settings::SettingsSection;
use systemprompt_ui_views::transcript::RowRef;

use super::super::{Effect, Event, LiveApp, work};
use super::brain::{BrainEffect, BrainEvent, admitted, is_open};

pub(super) fn reload_facts(app: &mut LiveApp) {
    let generation = app.brain.listing.begin(false);
    let filter = app.brain.listing.filter.clone();
    app.push(Effect::Brain(BrainEffect::Facts {
        generation,
        filter,
        after: None,
    }));
}

fn ready(app: &LiveApp) -> bool {
    admitted(app) && app.brain.feed.status == BrainStatus::Enabled
}

// Why: the list shows what is held and reads the facts and the queue
// again; a Brain not yet confirmed reads once the feed says it is enabled.
pub fn read(app: &mut LiveApp) {
    if !admitted(app) {
        return;
    }
    if ready(app) {
        reload_facts(app);
        app.push(Effect::Brain(BrainEffect::Proposals));
    }
}

// Why: a fact the pane shows, read with its timeline.
pub fn show_fact(app: &mut LiveApp, at: &RowRef) {
    let Some(id) = app.brain.fact_id(at) else {
        return;
    };
    app.brain.listing.selected = Some(id.clone());
    app.brain.detail = Some(FactDetail::loading(id.clone()));
    app.push(Effect::Brain(BrainEffect::Fact(id)));
}

// Why: a row opens its fact over the list in the pane, titled as the
// listing names it.
pub(super) fn open_fact(app: &mut LiveApp, at: &RowRef) {
    let Some(title) = app.brain.fact_id(at).and_then(|id| {
        app.brain
            .listing
            .fact(&id)
            .map(|fact| fact.subject.to_string())
    }) else {
        return;
    };
    work::work(
        app,
        WorkIntent::Open(WorkSubject::Fact {
            id: at.0.clone(),
            title,
        }),
    );
}

fn decide(app: &mut LiveApp, at: RowRef, decision: Decision) {
    let Some(id) = app.brain.proposal_id(&at) else {
        return;
    };
    if !app.brain.inbox.begin(&id, decision) {
        return;
    }
    app.brain.decided = Some(at);
    app.push(Effect::Brain(BrainEffect::Decide {
        id,
        approve: decision == Decision::Approve,
    }));
}

fn refilter(app: &mut LiveApp, filter: FactFilter) {
    if app.brain.listing.set_filter(filter) {
        reload_facts(app);
    }
}

// Why: one search field stands for both of core's typed filters: `kind:id`
// is a subject, a bare word a fact kind. Text that is neither leaves the
// filter as it was.
fn search(app: &mut LiveApp) {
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

fn toggle(app: &mut LiveApp, at: &RowRef) {
    let Some(status) = FactStatus::ALL.into_iter().find(|s| s.as_str() == at.0) else {
        return;
    };
    let mut filter = app.brain.listing.filter.clone();
    filter.toggle_status(status);
    refilter(app, filter);
}

fn more(app: &mut LiveApp) {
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

fn retry(app: &mut LiveApp) {
    if !ready(app) {
        return;
    }
    reload_facts(app);
    app.push(Effect::Brain(BrainEffect::Proposals));
    if let Some(id) = app.brain.detail.as_ref().map(|d| d.id.clone()) {
        app.brain.detail = Some(FactDetail::loading(id.clone()));
        app.push(Effect::Brain(BrainEffect::Fact(id)));
    }
}

pub fn intent(app: &mut LiveApp, intent: BrainIntent) {
    tracing::debug!(surface = "brain", intent = ?std::mem::discriminant(&intent), "a press reaches the host");
    match intent {
        BrainIntent::OpenFact(at) => open_fact(app, &at),
        BrainIntent::CloseFact => {
            app.brain.detail = None;
            app.brain.listing.selected = None;
            work::leave_detail(app, |s| matches!(s, WorkSubject::Fact { .. }));
        },
        BrainIntent::Accept(at) => decide(app, at, Decision::Approve),
        BrainIntent::Reject(at) => decide(app, at, Decision::Reject),
        BrainIntent::Confirm(_)
        | BrainIntent::TogglePin(_)
        | BrainIntent::AskRemove(_)
        | BrainIntent::KeepFact
        | BrainIntent::Remove(_)
        | BrainIntent::Show(_)
        | BrainIntent::Graph(_) => super::brain_actions::intent(app, intent),
        BrainIntent::ToggleFilter(at) => toggle(app, &at),
        BrainIntent::ClearFilters => {
            app.brain.search = TextEdit::default();
            app.brain.invalid_search = None;
            refilter(app, FactFilter::default());
        },
        BrainIntent::Search => search(app),
        BrainIntent::LoadMore => more(app),
        BrainIntent::RetryLoad => retry(app),
        BrainIntent::OpenInstance => app.open_settings(Some(SettingsSection::Account)),
        // Why: the instance offers no access request route, so the page
        // draws no Ask for access and no key reaches it (N13).
        BrainIntent::AskForAccess => {},
    }
}

impl LiveApp {
    fn on_brain_feed(&mut self, feed: BrainFeed) {
        let was = std::mem::replace(&mut self.brain.feed, feed);
        if feed.status != BrainStatus::Enabled {
            if was.status == BrainStatus::Enabled {
                self.brain.listing.clear();
                self.brain.inbox.clear();
                self.brain.detail = None;
                self.brain.decided = None;
                self.brain.acting = None;
                self.brain.refused = None;
                self.brain.removing = None;
            }
            return;
        }
        let became = was.status != BrainStatus::Enabled;
        if became || was.proposals != feed.proposals {
            self.push(Effect::Brain(BrainEffect::Proposals));
        }
        if is_open(self) && (became || was.facts != feed.facts) {
            reload_facts(self);
        }
    }

    pub(in super::super) fn on_brain(&mut self, event: BrainEvent) {
        match event {
            BrainEvent::Feed(feed) => self.on_brain_feed(feed),
            BrainEvent::Facts {
                generation,
                result: Ok(page),
            } => {
                self.brain.listing.apply(generation, page);
            },
            BrainEvent::Facts {
                generation,
                result: Err(failure),
            } => {
                self.brain.listing.fail(generation, failure);
            },
            BrainEvent::Proposals(result) => {
                self.brain.inbox.proposals = Load::settle(result);
            },
            BrainEvent::Fact { id, fact, timeline } => {
                if let Some(detail) = self.brain.detail.as_mut().filter(|d| d.id == id) {
                    detail.fact = Load::settle(*fact);
                    detail.timeline = Load::settle(timeline);
                }
            },
            BrainEvent::Acted { id, action, result } => {
                super::brain_actions::acted(self, id, action, result);
            },
            BrainEvent::Decided { id, result } => {
                let done = result.is_ok();
                self.brain.inbox.finish(&id, result);
                // Why: a decided proposal leaves the instance's queue, so the
                // queue is read again rather than waiting on the feed.
                if done {
                    self.push(Effect::Brain(BrainEffect::Proposals));
                }
            },
        }
    }
}

pub(super) fn failure(error: &BrainError) -> BrainFailure {
    BrainFailure::from(error)
}

pub async fn run(service: BrainService, effect: BrainEffect) -> Event {
    let heard = match effect {
        BrainEffect::Act { id, action } => super::brain_actions::run(&service, id, action).await,
        BrainEffect::Facts {
            generation,
            filter,
            after,
        } => {
            let query = FactQuery::from((&filter, after));
            let result = service.facts(&query).await.map_err(|e| failure(&e));
            BrainEvent::Facts { generation, result }
        },
        BrainEffect::Proposals => {
            BrainEvent::Proposals(service.proposals(None).await.map_err(|e| failure(&e)))
        },
        BrainEffect::Fact(id) => {
            let (fact, timeline) = tokio::join!(service.fact(&id), service.timeline(&id));
            BrainEvent::Fact {
                fact: Box::new(fact.map_err(|e| failure(&e))),
                timeline: timeline.map_err(|e| failure(&e)),
                id,
            }
        },
        BrainEffect::Decide { id, approve } => {
            let result = if approve {
                service.approve(&id).await
            } else {
                service.reject(&id).await
            };
            BrainEvent::Decided {
                result: result.map_err(|e| failure(&e)),
                id,
            }
        },
    };
    Event::Brain(heard)
}
