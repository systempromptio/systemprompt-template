//! The Brain page's presses and how the destination hears the service.

use systemprompt_device_members::brain::{BrainError, BrainFeed, BrainStatus};
use systemprompt_harness::client::screen::brain::{
    BrainFailure, Decision, FactDetail, FactFilter, Load,
};
use systemprompt_ui_views::brain::BrainIntent;
use systemprompt_ui_views::components::theme::rune::TextEdit;
use systemprompt_ui_views::frame::work::{WorkIntent, WorkSubject};
use systemprompt_ui_views::settings::SettingsSection;
use systemprompt_ui_views::transcript::RowRef;

use super::super::{Effect, LiveApp, work};
use super::brain::{BrainEffect, admitted, is_open};
use super::brain_filter::{more, refilter, search, toggle};
pub use super::brain_run::run;
use super::brain_views::{read_views, refresh_views};

pub(super) fn reload_facts(app: &mut LiveApp) {
    if app.brain.searched.is_some() {
        search(app);
        return;
    }
    let generation = app.brain.listing.begin(false);
    let filter = app.brain.listing.filter.clone();
    app.push(Effect::Brain(BrainEffect::Facts {
        generation,
        filter,
        after: None,
    }));
}

pub(super) fn ready(app: &LiveApp) -> bool {
    admitted(app) && app.brain.feed.status == BrainStatus::Enabled
}

fn people(app: &LiveApp) -> std::collections::BTreeMap<String, String> {
    let Some(directory) = app.members.messages.directory.as_ref() else {
        return app.brain.people.clone();
    };
    std::iter::once(&directory.me)
        .chain(directory.people.iter())
        .map(|person| {
            let name = person
                .display_name
                .clone()
                .filter(|n| !n.trim().is_empty())
                .unwrap_or_else(|| person.username.clone());
            (person.id.as_str().to_owned(), name)
        })
        .collect()
}

pub fn read(app: &mut LiveApp) {
    if !admitted(app) {
        return;
    }
    app.brain.me = super::brain_form::me(app);
    app.brain.people = people(app);
    if ready(app) {
        reload_facts(app);
        app.push(Effect::Brain(BrainEffect::Proposals));
        read_views(app);
    }
}

pub fn show_fact(app: &mut LiveApp, at: &RowRef) {
    let Some(id) = crate::live::destinations::brain::fact_id(at) else {
        return;
    };
    app.brain.listing.selected = Some(id.clone());
    app.brain.detail = Some(FactDetail::loading(id.clone()));
    app.brain.why = Load::Loading;
    app.brain.editing = None;
    app.brain.erasing = None;
    app.push(Effect::Brain(BrainEffect::Why(id.clone())));
    app.push(Effect::Brain(BrainEffect::Fact(id)));
}

pub(super) fn open_fact(app: &mut LiveApp, at: &RowRef) {
    let Some(id) = crate::live::destinations::brain::fact_id(at) else {
        return;
    };
    let title = app
        .brain
        .known_fact(&id)
        .map_or_else(|| super::brain::LABEL.to_owned(), |f| f.subject.to_string());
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
    refresh_views(app, true);
    if let Some(id) = app.brain.detail.as_ref().map(|d| d.id.clone()) {
        app.brain.detail = Some(FactDetail::loading(id.clone()));
        app.brain.why = Load::Loading;
        app.push(Effect::Brain(BrainEffect::Why(id.clone())));
        app.push(Effect::Brain(BrainEffect::Fact(id)));
    }
}

pub(super) fn close_fact(app: &mut LiveApp) {
    app.brain.detail = None;
    app.brain.why = Load::Idle;
    app.brain.listing.selected = None;
    app.brain.editing = None;
    app.brain.erasing = None;
    work::leave_detail(app, |s| matches!(s, WorkSubject::Fact { .. }));
}

pub fn intent(app: &mut LiveApp, intent: BrainIntent) {
    tracing::debug!(surface = "brain", intent = ?std::mem::discriminant(&intent), "a press reaches the host");
    match intent {
        BrainIntent::OpenFact(at) => open_fact(app, &at),
        BrainIntent::CloseFact => close_fact(app),
        BrainIntent::Accept(at) => decide(app, at, Decision::Approve),
        BrainIntent::Reject(at) => decide(app, at, Decision::Reject),
        BrainIntent::Confirm(_)
        | BrainIntent::TogglePin(_)
        | BrainIntent::AskRemove(_)
        | BrainIntent::KeepFact
        | BrainIntent::Remove(_)
        | BrainIntent::AskDispute(_)
        | BrainIntent::Dispute(..)
        | BrainIntent::Show(_) => super::brain_actions::intent(app, intent),
        BrainIntent::Graph(_)
        | BrainIntent::GraphKind(_)
        | BrainIntent::GraphTopic(_)
        | BrainIntent::GraphDepth(_)
        | BrainIntent::GraphLayout(_)
        | BrainIntent::GraphFind
        | BrainIntent::GraphFit
        | BrainIntent::GraphPick(_)
        | BrainIntent::CloseSubject => super::brain_graph::intent(app, intent),
        BrainIntent::Tab(_)
        | BrainIntent::Kinds(_)
        | BrainIntent::OpenKind(_)
        | BrainIntent::Topic(_)
        | BrainIntent::Audience(_)
        | BrainIntent::OpenRecall(_)
        | BrainIntent::MoreRecalls
        | BrainIntent::AskResolve(_)
        | BrainIntent::Resolve(_)
        | BrainIntent::CancelResolve
        | BrainIntent::Replay(_)
        | BrainIntent::CloseReplay => super::brain_review::intent(app, intent),
        BrainIntent::AskErase(_)
        | BrainIntent::Erase(_)
        | BrainIntent::EditFields(_)
        | BrainIntent::SaveFields
        | BrainIntent::CancelEdit
        | BrainIntent::EditFlag(_) => super::brain_edit::intent(app, intent),
        BrainIntent::AddFact
        | BrainIntent::FormKind(_)
        | BrainIntent::SubmitFact
        | BrainIntent::CloseForm
        | BrainIntent::FormFlag(_) => super::brain_form::intent(app, intent),
        BrainIntent::ToggleFilter(at) => toggle(app, &at),
        BrainIntent::ClearFilters => {
            app.brain.search = TextEdit::default();
            app.brain.invalid_search = None;
            app.brain.searched = None;
            app.brain.topic = None;
            refilter(app, FactFilter::default());
        },
        BrainIntent::Search => search(app),
        BrainIntent::LoadMore => more(app),
        BrainIntent::RetryLoad => retry(app),
        BrainIntent::OpenInstance => app.open_settings(Some(SettingsSection::Account)),
        BrainIntent::OpenKnowledge => super::brain_knowledge::open(app),
    }
}

impl LiveApp {
    fn on_brain_feed(&mut self, feed: BrainFeed) {
        let was = std::mem::replace(&mut self.brain.feed, feed);
        if feed.status != BrainStatus::Enabled {
            if was.status == BrainStatus::Enabled {
                let keep = (self.brain.feed, self.brain.tab, self.brain.layout);
                self.brain = super::brain::BrainState::default();
                (self.brain.feed, self.brain.tab, self.brain.layout) = keep;
            }
            return;
        }
        let became = was.status != BrainStatus::Enabled;
        if became || was.proposals != feed.proposals {
            self.push(Effect::Brain(BrainEffect::Proposals));
        }
        if is_open(self) && (became || was.facts != feed.facts) {
            reload_facts(self);
            refresh_views(self, became);
        }
    }

    pub(in super::super) fn on_brain(&mut self, event: super::brain::BrainEvent) {
        use super::brain::BrainEvent as E;
        match event {
            E::Feed(feed) => self.on_brain_feed(feed),
            E::Facts {
                generation,
                result: Ok(page),
            } => {
                let page = self.brain.heard_page(page);
                self.brain.listing.apply(generation, page);
            },
            E::Facts {
                generation,
                result: Err(failure),
            } => {
                self.brain.listing.fail(generation, failure);
            },
            E::Proposals(result) => self.brain.inbox.proposals = Load::settle(result),
            E::Fact { id, fact, timeline } => {
                let fact = (*fact).map(|view| self.brain.heard(view));
                if let Some(detail) = self.brain.detail.as_mut().filter(|d| d.id == id) {
                    detail.fact = Load::settle(fact);
                    detail.timeline = Load::settle(timeline);
                }
            },
            E::Acted { id, action, result } => {
                super::brain_actions::acted(self, id, action, result);
            },
            E::Disputed { id, reason, result } => {
                super::brain_actions::disputed(self, id, reason, result);
            },
            E::Why { id, result } => {
                if self.brain.detail.as_ref().is_some_and(|d| d.id == id) {
                    self.brain.why =
                        Load::settle((*result).map(|why| super::brain_review::why_body(&why)));
                }
            },
            E::Entered(result) => super::brain_form::entered(self, result),
            E::Decided { id, result } => {
                let done = result.is_ok();
                self.brain.inbox.finish(&id, result);
                if done {
                    self.push(Effect::Brain(BrainEffect::Proposals));
                }
            },
            other => super::brain_views::heard(self, other),
        }
    }
}

pub(super) fn failure(error: &BrainError) -> BrainFailure {
    BrainFailure::from(error)
}
