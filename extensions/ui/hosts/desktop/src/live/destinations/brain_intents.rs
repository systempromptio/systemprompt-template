//! The Brain page's presses and the service effects they start.

use systemprompt_harness::client::screen::brain::{
    BrainFailure, Decision, FactDetail, FactFilter, Load,
};
use systemprompt_harness::members::brain::{
    BrainError, BrainFeed, BrainService, BrainStatus, FactQuery,
};
use systemprompt_ui_views::brain::BrainIntent;
use systemprompt_ui_views::components::theme::rune::TextEdit;
use systemprompt_ui_views::frame::work::{WorkIntent, WorkSubject};
use systemprompt_ui_views::settings::SettingsSection;
use systemprompt_ui_views::transcript::RowRef;

use super::super::{Effect, Event, LiveApp, work};
use super::brain::{BrainEffect, BrainEvent, admitted, is_open};
use super::brain_filter::{more, refilter, search, toggle};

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
pub fn read(app: &mut LiveApp) {
    if !admitted(app) {
        return;
    }
    if ready(app) {
        reload_facts(app);
        app.push(Effect::Brain(BrainEffect::Proposals));
    }
}
pub fn show_fact(app: &mut LiveApp, at: &RowRef) {
    let Some(id) = app.brain.fact_id(at) else {
        return;
    };
    app.brain.listing.selected = Some(id.clone());
    app.brain.detail = Some(FactDetail::loading(id.clone()));
    app.brain.why = Load::Loading;
    app.push(Effect::Brain(BrainEffect::Why(id.clone())));
    app.push(Effect::Brain(BrainEffect::Fact(id)));
}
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

fn retry(app: &mut LiveApp) {
    if !ready(app) {
        return;
    }
    reload_facts(app);
    app.push(Effect::Brain(BrainEffect::Proposals));
    if let Some(id) = app.brain.detail.as_ref().map(|d| d.id.clone()) {
        app.brain.detail = Some(FactDetail::loading(id.clone()));
        app.brain.why = Load::Loading;
        app.push(Effect::Brain(BrainEffect::Why(id.clone())));
        app.push(Effect::Brain(BrainEffect::Fact(id)));
    }
}

pub fn intent(app: &mut LiveApp, intent: BrainIntent) {
    tracing::debug!(surface = "brain", intent = ?std::mem::discriminant(&intent), "a press reaches the host");
    match intent {
        BrainIntent::OpenFact(at) => open_fact(app, &at),
        BrainIntent::CloseFact => {
            app.brain.detail = None;
            app.brain.why = Load::Idle;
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
        | BrainIntent::AskDispute(_)
        | BrainIntent::Dispute(..)
        | BrainIntent::Show(_)
        | BrainIntent::Graph(_) => super::brain_actions::intent(app, intent),
        BrainIntent::Tab(_)
        | BrainIntent::Kinds(_)
        | BrainIntent::OpenKind(_)
        | BrainIntent::Audience(_)
        | BrainIntent::OpenRecall(_) => super::brain_review::intent(app, intent),
        BrainIntent::AddFact
        | BrainIntent::FormKind(_)
        | BrainIntent::SubmitFact
        | BrainIntent::CloseForm => super::brain_form::intent(app, intent),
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
                self.brain.disputing = None;
                self.brain.why = Load::Idle;
                self.brain.form = None;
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
            BrainEvent::Disputed { id, reason, result } => {
                super::brain_actions::disputed(self, id, reason, result);
            },
            BrainEvent::Why { id, result } => {
                if self.brain.detail.as_ref().is_some_and(|d| d.id == id) {
                    self.brain.why =
                        Load::settle((*result).map(|why| super::brain_review::why_body(&why)));
                }
            },
            BrainEvent::Entered(result) => super::brain_form::entered(self, result),
            BrainEvent::Decided { id, result } => {
                let done = result.is_ok();
                self.brain.inbox.finish(&id, result);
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
        BrainEffect::Why(id) => {
            let result = service.why(&id, None).await.map_err(|e| failure(&e));
            BrainEvent::Why {
                result: Box::new(result),
                id,
            }
        },
        BrainEffect::Enter(fact) => BrainEvent::Entered(
            service
                .enter(&fact)
                .await
                .map(|_| ())
                .map_err(|e| failure(&e)),
        ),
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
