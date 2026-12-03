//! The routine form and the credentials pane joined to the store and the
//! farm: a form opened on a new or an existing routine, its save checked by
//! core's reading of the schedule and kept through the store, and the pane's
//! save, revoke and grant.

use std::time::{SystemTime, UNIX_EPOCH};

use chrono::{DateTime, Utc};
use systemprompt_routines::store::LocalEdit;
use systemprompt_ui_views::components::feedback::Tone;
use systemprompt_ui_views::components::locale::Catalogue;
use systemprompt_ui_views::components::toast::ToastSpec;
use systemprompt_ui_views::scheduled::credentials::CredentialHealth;
use systemprompt_ui_views::scheduled::form::{
    FormAgent, FormChoices, FormCredential, RoutineDraft, RoutineForm, RoutineFormHost,
    RoutineFormRequest,
};
use systemprompt_ui_views::transcript::RowRef;

use super::super::{Effect, LiveApp};
use super::ScheduledPage;
use super::convert::{definition_of, draft_of, schedule_words};
use super::credentials::held_kind;
use super::effect::{ScheduledEffect, ScheduledProblem};
use super::intents::{fresh_id, send_edit};
use super::words::ScheduledHostWords as W;

// Why: the zone a new routine starts in; the form's zone picker changes it.
const ZONE: &str = "UTC";

fn now_s() -> f64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0.0, |d| d.as_secs_f64())
}

// Why: an open form checks a once routine's moment against now and
// previews the next runs from it, and offers the agents read since it
// opened; the host's poll keeps both current.
pub(crate) fn follow(app: &mut LiveApp, now: DateTime<Utc>) {
    let agents = app.scheduled.form.is_some().then(|| agents(app));
    if let (Some(form), Some(agents)) = (app.scheduled.form.as_mut(), agents) {
        form.now = now;
        if form.choices.agents != agents {
            form.choices.agents = agents;
        }
    }
}

pub(super) fn toast(app: &mut LiveApp, title: W, problem: ScheduledProblem) {
    let locale = app.locale;
    let spec =
        ToastSpec::new(Tone::Warning, title.text(locale)).description(problem.words().text(locale));
    app.toast_at(spec, None, now_s());
}

// Why: a routine runs with an agent a session can start with, so the
// form offers the primary agents the engine found for the open project.
fn agents(app: &LiveApp) -> Vec<FormAgent> {
    app.settings
        .catalog
        .held
        .as_ref()
        .map(|catalog| {
            catalog
                .agents
                .iter()
                .filter(|a| a.primary)
                .map(|a| FormAgent {
                    id: a.id.0.clone(),
                    name: a.name.clone(),
                })
                .collect()
        })
        .unwrap_or_default()
}

fn choices(app: &LiveApp, attached: &[String]) -> FormChoices {
    FormChoices {
        agents: agents(app),
        agent_required: false,
        models: app.models.iter().map(|m| m.id.clone()).collect(),
        credentials: app
            .scheduled
            .held
            .iter()
            .filter(|held| !held.cloud)
            .map(|held| FormCredential {
                name: held.name.clone(),
                kind: held_kind(held),
                health: CredentialHealth::Ready,
                attached: attached.contains(&held.name),
            })
            .collect(),
        cloud: app.scheduled.cloud.clone(),
        max_rows: 0,
    }
}

fn show_form(app: &mut LiveApp, mut form: RoutineForm) {
    form.locale = app.locale;
    app.scheduled.form = Some(form);
    if app.settings.catalog.held.is_none() {
        app.read_catalog();
    }
    app.scheduled.page = ScheduledPage::Form;
    app.push(Effect::Scheduled(ScheduledEffect::Credentials));
}

pub(super) fn open_create(app: &mut LiveApp) {
    app.scheduled.editing = None;
    let spread = app.scheduled.store.as_ref().map_or(0, |s| s.routines.len());
    let form = RoutineForm::create(choices(app, &[]), ZONE, Utc::now(), spread);
    show_form(app, form);
}

pub(super) fn open_edit(app: &mut LiveApp, at: &RowRef) {
    let Some(stored) = app.scheduled.stored(at).cloned() else {
        return;
    };
    let draft = draft_of(&stored.definition);
    let zone = match &draft.when {
        systemprompt_ui_views::scheduled::form::RoutineWhen::Cron { zone, .. } => zone.clone(),
        _ => ZONE.to_owned(),
    };
    let form = RoutineForm::edit(&draft, choices(app, &draft.credentials), &zone, Utc::now());
    app.scheduled.editing = Some(stored.id);
    show_form(app, form);
}

// Why: Back leaves the page in hand for the one under it: the credentials
// pane for the form that opened it, the form for its routine or the list.
pub(super) fn back(app: &mut LiveApp) {
    let s = &mut app.scheduled;
    s.page = match s.page {
        ScheduledPage::Credentials if s.form.is_some() => ScheduledPage::Form,
        ScheduledPage::Form => {
            s.form = None;
            s.editing.take().map_or(ScheduledPage::List, |id| {
                ScheduledPage::Detail(RowRef(id.to_string()))
            })
        },
        _ => ScheduledPage::List,
    };
}

fn save(app: &mut LiveApp, draft: &RoutineDraft) {
    let base = app
        .scheduled
        .editing
        .as_ref()
        .and_then(|id| app.scheduled.stored(&RowRef(id.to_string())))
        .map(|s| s.definition.clone());
    let definition = definition_of(draft, base.as_ref());
    if let Some(problem) = schedule_words(&definition) {
        let words = problem.text(app.locale).to_owned();
        if let Some(form) = app.scheduled.form.as_mut() {
            form.finish_save(Some(words));
        }
        return;
    }
    let editing = app.scheduled.editing.clone();
    let Some(id) = editing.or_else(fresh_id) else {
        return;
    };
    let edit = if app.scheduled.editing.is_some() {
        LocalEdit::Update {
            id: id.clone(),
            definition,
        }
    } else {
        LocalEdit::Create {
            id: id.clone(),
            definition,
        }
    };
    let ticket = send_edit(app, edit, None);
    app.scheduled.saving = Some((ticket, id));
}

// Why: the store's answer to the form's save: kept, the routine's page;
// refused, the form stays with the failure named.
pub(super) fn saved(app: &mut LiveApp, result: Result<(), ScheduledProblem>) {
    let locale = app.locale;
    let Some((_, id)) = app.scheduled.saving.take() else {
        return;
    };
    match result {
        Ok(()) => {
            app.scheduled.form = None;
            app.scheduled.editing = None;
            app.scheduled.page = ScheduledPage::Detail(RowRef(id.to_string()));
        },
        Err(problem) => {
            if let Some(form) = app.scheduled.form.as_mut() {
                form.finish_save(Some(problem.words().text(locale).to_owned()));
            }
        },
    }
}

fn form_request(app: &mut LiveApp, request: RoutineFormRequest) {
    match request {
        RoutineFormRequest::Save(draft) => save(app, &draft),
        RoutineFormRequest::Close => back(app),
        RoutineFormRequest::ManageCredentials => {
            app.scheduled.page = ScheduledPage::Credentials;
            app.scheduled.credentials.locale = app.locale;
            app.push(Effect::Scheduled(ScheduledEffect::Credentials));
        },
        RoutineFormRequest::Retry => app.push(Effect::Scheduled(ScheduledEffect::Credentials)),
    }
}

pub(super) fn refresh_choices(app: &mut LiveApp) {
    let Some(attached) = app.scheduled.form.as_ref().map(|f| f.draft().credentials) else {
        return;
    };
    let fresh = choices(app, &attached);
    if let Some(form) = app.scheduled.form.as_mut() {
        form.choices.credentials = fresh.credentials;
        form.choices.cloud = fresh.cloud;
    }
}

impl RoutineFormHost for LiveApp {
    fn routine_form(&mut self) -> &mut RoutineForm {
        self.scheduled
            .form
            .get_or_insert_with(|| RoutineForm::create(FormChoices::default(), ZONE, Utc::now(), 0))
    }

    fn routine_form_request(&mut self, request: RoutineFormRequest) {
        form_request(self, request);
    }
}
