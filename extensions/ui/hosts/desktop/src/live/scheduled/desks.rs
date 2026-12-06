//! Runs, routine proposals and plans joined to Scheduled's page.
//!
//! The runs panel and a run's viewer poll the farm through one
//! [`RunsService`], built again each time the applied instance changes; a
//! press with no instance applied is answered as not connected. The proposal
//! cards follow the routines extension's proposal desk, and an accepted card
//! is carried out (an edit to the store, a run started, the task settings
//! kept, the credentials pane opened); the plans panel and its dock read the
//! plan files under the open project.

use std::sync::Arc;

use chrono::Utc;
use systemprompt_routines::model::RunId;
use systemprompt_routines::proposals::DeskEvent;
use systemprompt_ui_sections::scheduled::ScheduledNoticeTitle;
use systemprompt_ui_views::components::locale::Locale;
use systemprompt_ui_views::plans::{PlanDockIntent, PlansPanelIntent};
use systemprompt_ui_views::scheduled::proposals::RoutineProposalIntent;
use systemprompt_ui_views::scheduled::runs::{RunViewIntent, RunsPanelIntent};
use systemprompt_ui_views::transcript::RowRef;

use super::super::runner::{ServiceLink, link};
use super::super::services::Services;
use super::super::{Effect, Event, LiveApp};
use super::effect::{ScheduledEffect, handle_problem};
use super::plans::{PlansDesk, PlansEffect, PlansEvent, carry_with};
use super::runs::proposals::{ProposalCards, ProposalOutcome};
use super::runs::{POLL_IDLE, RunsDesk, RunsEffect, RunsEvent, RunsRoutine, RunsService};
use super::{ScheduledPage, forms, intents};
use systemprompt_ui_views::scheduled::runs::RunAction;

/// The runs views, the proposal cards and the plans as this window holds them.
#[derive(Debug, Default)]
pub struct ScheduledDesks {
    pub runs: RunsDesk,
    pub cards: ProposalCards,
    pub plans: PlansDesk,
    pub chat: super::cloud_chat::CloudChatDesk,
}

impl ScheduledDesks {
    pub fn set_locale(&mut self, locale: Locale) {
        self.runs.set_locale(locale);
        self.cards.set_locale(locale);
        self.plans.set_locale(locale);
        self.chat.model.locale = locale;
    }
}

/// What the runs views and the plans ask of the services.
#[derive(Debug, Clone)]
pub enum DesksEffect {
    Runs(RunsEffect),
    Plans(PlansEffect),
    Chat(super::cloud_chat::ChatEffect),
}

/// What the farm, the plan files and the proposal desk answered.
#[derive(Debug, Clone)]
pub enum DesksEvent {
    Runs(RunsEvent),
    Plans(PlansEvent),
    Heard(Vec<DeskEvent>),
    CloudDue,
    Chat(super::cloud_chat::ChatEvent),
}

// Why: one farm watch per applied instance, kept with the instance it was
// made for; until one is applied a poll waits and asks again.
fn runs_service(s: &Services) -> Option<RunsService> {
    let instance = s.routines.instance();
    let made = s
        .held
        .runs
        .lock()
        .ok()?
        .as_ref()
        .filter(|(made, _)| *made == instance)
        .map(|(_, service)| service.clone());
    if made.is_some() {
        return made;
    }
    let fresh = s
        .routines
        .farm()
        .ok()
        .map(|farm| RunsService::new(farm, Utc::now()));
    *s.held.runs.lock().ok()? = fresh.clone().map(|service| (instance, service));
    fresh
}

// Why: a press the viewer waits on, answered at once when no farm is there.
const fn not_connected(effect: &RunsEffect) -> Option<RunsEvent> {
    let action = match effect {
        RunsEffect::Read(_) => None,
        RunsEffect::Cancel(_) => Some(RunAction::Cancel),
        RunsEffect::Rerun(_) => Some(RunAction::Rerun),
        RunsEffect::Answer { .. } => Some(RunAction::Answer),
        RunsEffect::Reply { .. } => Some(RunAction::Reply),
        RunsEffect::Poll | RunsEffect::Wake(_) | RunsEffect::OpenChat(_) => return None,
    };
    Some(RunsEvent::NotConnected(action))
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
            if let RunsEvent::Polled(Ok(events)) = &event {
                super::runs::tell(app, events);
            }
            let out = app.desks.runs.on_event(event, Utc::now());
            push_runs(app, out);
        },
        DesksEvent::Plans(event) => app.desks.plans.on_event(event),
        DesksEvent::Chat(event) => super::cloud_chat::on_event(app, event),
        DesksEvent::Heard(events) => super::desks_cloud::heard(app, events),
        DesksEvent::CloudDue => super::desks_cloud::cloud_check(app, true),
    }
}

fn due_after(link: &'static ServiceLink, after: std::time::Duration) {
    link.follow_task("runs due", async move {
        tokio::time::sleep(after).await;
        link.post(Event::Desks(DesksEvent::Runs(RunsEvent::Due)));
    });
}

// Why: a run's cloud chat opens on the run's page (`cloud_chat`).
pub fn run(link: &'static ServiceLink, effect: DesksEffect) {
    match effect {
        DesksEffect::Runs(RunsEffect::Wake(after)) => due_after(link, after),
        DesksEffect::Runs(RunsEffect::OpenChat(chat)) => super::cloud_chat::opened(link, &chat),
        DesksEffect::Chat(effect) => super::cloud_chat::run(link, effect),
        DesksEffect::Runs(effect) => match runs_service(&link.services) {
            Some(service) => {
                link.spawn_task("runs desk", async move {
                    if let Some(event) = service.carry(effect).await {
                        link.post(Event::Desks(DesksEvent::Runs(event)));
                    }
                });
            },
            None if matches!(effect, RunsEffect::Poll) => due_after(link, POLL_IDLE),
            None => {
                if let Some(event) = not_connected(&effect) {
                    link.post(Event::Desks(DesksEvent::Runs(event)));
                }
            },
        },
        DesksEffect::Plans(effect) => {
            let runner = Arc::clone(&link.services.plans);
            link.spawn_task("plans desk", async move {
                let carried = move || carry_with(effect, Some(runner.as_ref()));
                let event = tokio::task::spawn_blocking(carried).await;
                if let Ok(event) = event {
                    link.post(Event::Desks(DesksEvent::Plans(event)));
                }
            });
        },
    }
}

// Why: the runs panel, for one routine when named, polled from here on.
pub fn show_runs(app: &mut LiveApp, routine: Option<RunsRoutine>) {
    app.scheduled.page = ScheduledPage::Runs;
    app.desks.runs.show_routine(routine, Utc::now());
    let out = app.desks.runs.start();
    push_runs(app, out);
    if let Some(at) = super::runs::entry(&app.desks.runs) {
        open_run(app, &at);
    }
}

// Why: a routine shown from elsewhere (Edit on a run, a decided proposal):
// Scheduled opens on its detail, as a press on its row does.
pub fn focus_routine(app: &mut LiveApp, at: RowRef) {
    super::open(app);
    super::intent(
        app,
        systemprompt_ui_views::scheduled::ScheduledIntent::Open(at),
    );
}

// Why: Edit on a run opens the routine its launch names, else the one the
// panel is scoped to; a run that names none opens Scheduled's list.
pub fn edit_routine(app: &mut LiveApp) {
    let runs = &app.desks.runs;
    let named = runs
        .open
        .as_ref()
        .and_then(|id| runs.tasks.get(id)?.origin_context.as_ref())
        .and_then(|context| {
            ["routineId", "routine"]
                .iter()
                .find_map(|key| context.get(*key)?.as_str().map(str::to_owned))
        })
        .or_else(|| runs.routine.as_ref().map(|routine| routine.id.to_string()));
    match named {
        Some(id) => focus_routine(app, RowRef(id)),
        None => super::open(app),
    }
}

pub fn open_run(app: &mut LiveApp, at: &RowRef) {
    if let Some(session) = super::runs::local_session(app.scheduled_source.store.as_ref(), at) {
        app.select(session);
        return;
    }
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
        app.desks.plans.panel.runner |= link().is_some();
        let out = app.desks.plans.show(work);
        push_plans(app, out);
    }
}

pub fn run_view(app: &mut LiveApp, intent: RunViewIntent) {
    super::super::intents::pressed("run-view", &intent);
    if intent == RunViewIntent::Edit {
        edit_routine(app);
        return;
    }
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
    let now = Utc::now().timestamp_millis();
    match app.desks.cards.on_intent(desk, intent, (fresh, now)) {
        Some(ProposalOutcome::Edit(edit)) => {
            intents::send_edit(app, *edit);
        },
        Some(ProposalOutcome::Run(id)) => intents::run_now(app, &RowRef(id.to_string())),
        Some(ProposalOutcome::Settings(settings)) => {
            if let Err(error) = link.services.routines.set_task_settings(settings) {
                forms::toast(
                    app,
                    ScheduledNoticeTitle::NotChanged,
                    handle_problem(&error),
                );
            }
        },
        Some(ProposalOutcome::Credentials) => {
            app.scheduled.page = ScheduledPage::Credentials;
            app.scheduled.credentials.locale = app.locale;
            app.push(Effect::Scheduled(ScheduledEffect::Credentials));
        },
        None => {},
    }
}

pub fn plans_panel(app: &mut LiveApp, intent: PlansPanelIntent) {
    super::super::intents::pressed("plans-panel", &intent);
    app.desks.plans.person = super::plans::signed_person(&app.accounts);
    let out = app.desks.plans.on_panel(intent);
    push_plans(app, out);
}

pub fn plan_dock(app: &mut LiveApp, intent: PlanDockIntent) {
    super::super::intents::pressed("plan-dock", &intent);
    let out = app.desks.plans.on_dock(intent);
    push_plans(app, out);
}
