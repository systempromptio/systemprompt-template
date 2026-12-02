//! Runs, routine proposals and plans joined to Scheduled's page.
//!
//! The runs panel and a run's viewer poll the farm through one
//! [`RunsService`], built the first time the applied instance reaches the
//! farm; the proposal cards follow the routines extension's proposal desk, and
//! an accepted card's routine goes to the store like any other edit; the plans
//! panel and its dock read the plan files under the open project.

use std::sync::OnceLock;

use chrono::Utc;
use systemprompt_routines::model::RunId;
use systemprompt_routines::proposals::DeskEvent;
use systemprompt_ui_views::components::locale::Locale;
use systemprompt_ui_views::plans::{PlanDockIntent, PlansPanelIntent};
use systemprompt_ui_views::scheduled::proposals::RoutineProposalIntent;
use systemprompt_ui_views::scheduled::runs::{RunViewIntent, RunsPanelIntent};
use systemprompt_ui_views::transcript::RowRef;

use super::super::runner::{ServiceLink, link};
use super::super::services::Services;
use super::super::{Effect, Event, LiveApp};
use super::plans::{PlansDesk, PlansEffect, PlansEvent, carry};
use super::runs::proposals::ProposalCards;
use super::runs::{POLL_IDLE, RunsDesk, RunsEffect, RunsEvent, RunsService};
use super::{ScheduledPage, intents};

/// The runs views, the proposal cards and the plans as this window holds them.
#[derive(Debug, Default)]
pub struct ScheduledDesks {
    pub runs: RunsDesk,
    pub cards: ProposalCards,
    pub plans: PlansDesk,
}

impl ScheduledDesks {
    pub fn set_locale(&mut self, locale: Locale) {
        self.runs.set_locale(locale);
        self.cards.set_locale(locale);
        self.plans.set_locale(locale);
    }
}

/// What the runs views and the plans ask of the services.
#[derive(Debug, Clone)]
pub enum DesksEffect {
    Runs(RunsEffect),
    Plans(PlansEffect),
}

/// What the farm, the plan files and the proposal desk answered.
#[derive(Debug, Clone)]
pub enum DesksEvent {
    Runs(RunsEvent),
    Plans(PlansEvent),
    Heard(Vec<DeskEvent>),
}

// Why: one farm watch for the window's life, made once an instance is
// applied; until then a poll waits and asks again.
static RUNS: OnceLock<RunsService> = OnceLock::new();

fn runs_service(s: &Services) -> Option<RunsService> {
    if let Some(service) = RUNS.get() {
        return Some(service.clone());
    }
    let farm = s.routines.farm().ok()?;
    Some(
        RUNS.get_or_init(|| RunsService::new(farm, Utc::now()))
            .clone(),
    )
}

fn push_runs(app: &mut LiveApp, effects: Vec<RunsEffect>) {
    for effect in effects {
        app.push(Effect::Desks(DesksEffect::Runs(effect)));
    }
}

fn push_plans(app: &mut LiveApp, effects: Vec<PlansEffect>) {
    for effect in effects {
        app.push(Effect::Desks(DesksEffect::Plans(effect)));
    }
}

pub fn on_event(app: &mut LiveApp, heard: DesksEvent) {
    match heard {
        DesksEvent::Runs(event) => {
            let out = app.desks.runs.on_event(event, Utc::now());
            push_runs(app, out);
        },
        DesksEvent::Plans(event) => app.desks.plans.on_event(event),
        DesksEvent::Heard(events) => {
            for event in events {
                app.desks.cards.heard(event);
            }
        },
    }
}

fn due_after(link: &'static ServiceLink, after: std::time::Duration) {
    link.runtime.spawn(async move {
        tokio::time::sleep(after).await;
        link.post(Event::Desks(DesksEvent::Runs(RunsEvent::Due)));
    });
}

// Why: a run's cloud chat has no page in this window yet; the viewer's
// Open chat does nothing until it has.
pub fn run(link: &'static ServiceLink, effect: DesksEffect) {
    match effect {
        DesksEffect::Runs(RunsEffect::Wake(after)) => due_after(link, after),
        DesksEffect::Runs(RunsEffect::OpenChat(_)) => {},
        DesksEffect::Runs(effect) => match runs_service(&link.services) {
            Some(service) => {
                link.runtime.spawn(async move {
                    if let Some(event) = service.carry(effect).await {
                        link.post(Event::Desks(DesksEvent::Runs(event)));
                    }
                });
            },
            None if matches!(effect, RunsEffect::Poll) => due_after(link, POLL_IDLE),
            None => {},
        },
        DesksEffect::Plans(effect) => {
            link.runtime.spawn(async move {
                let event = tokio::task::spawn_blocking(move || carry(effect)).await;
                if let Ok(event) = event {
                    link.post(Event::Desks(DesksEvent::Plans(event)));
                }
            });
        },
    }
}

// Why: the runs panel, for one routine when named, polled from here on.
pub fn show_runs(app: &mut LiveApp, routine: Option<String>) {
    app.scheduled.page = ScheduledPage::Runs;
    app.desks.runs.show_routine(routine, Utc::now());
    let out = app.desks.runs.start();
    push_runs(app, out);
}

pub fn open_run(app: &mut LiveApp, at: &RowRef) {
    let Ok(id) = RunId::try_new(at.0.clone()) else {
        return;
    };
    app.scheduled.page = ScheduledPage::Run;
    let mut out = app.desks.runs.start();
    out.extend(app.desks.runs.open_run(id));
    push_runs(app, out);
}

pub fn show_plans(app: &mut LiveApp) {
    app.scheduled.page = ScheduledPage::Plans;
    if let Some(work) = app.project.clone() {
        let out = app.desks.plans.show(work);
        push_plans(app, out);
    }
}

pub fn run_view(app: &mut LiveApp, intent: RunViewIntent) {
    super::super::intents::pressed("run-view", &intent);
    if intent == RunViewIntent::Back {
        app.scheduled.page = ScheduledPage::Runs;
    }
    let out = app.desks.runs.on_view(intent);
    push_runs(app, out);
}

pub fn runs_panel(app: &mut LiveApp, intent: RunsPanelIntent) {
    super::super::intents::pressed("runs-panel", &intent);
    if matches!(intent, RunsPanelIntent::Open(_)) {
        app.scheduled.page = ScheduledPage::Run;
    }
    let out = app.desks.runs.on_panel(intent, Utc::now());
    push_runs(app, out);
}

// Why: the proposal desk lives with the services, so a card is answered
// only in a window joined to them.
pub fn proposal(app: &mut LiveApp, intent: RoutineProposalIntent) {
    super::super::intents::pressed("routine-proposal", &intent);
    let (Some(link), Some(fresh)) = (link(), intents::fresh_id()) else {
        return;
    };
    let desk = link.services.routines.desk();
    if let Some(edit) = app.desks.cards.on_intent(desk, intent, fresh) {
        intents::send_edit(app, edit, None);
    }
}

pub fn plans_panel(app: &mut LiveApp, intent: PlansPanelIntent) {
    super::super::intents::pressed("plans-panel", &intent);
    let out = app.desks.plans.on_panel(intent);
    push_plans(app, out);
}

pub fn plan_dock(app: &mut LiveApp, intent: PlanDockIntent) {
    super::super::intents::pressed("plan-dock", &intent);
    app.desks.plans.on_dock(intent);
}
