//! The routine form joined to this window and the store: the form the
//! section asks for built on a new or an existing routine with the agents,
//! models and credentials this window offers, and its save checked by core's
//! reading of the schedule and sent to the store.

use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use chrono::{DateTime, Utc};
use systemprompt_routines::store::LocalEdit;
use systemprompt_ui_sections::scheduled::{
    ScheduledAnswer, ScheduledAsked, ScheduledNotice, ScheduledNoticeTitle, ScheduledProblem,
    Ticket, answer,
};
use systemprompt_ui_views::components::feedback::Tone;
use systemprompt_ui_views::components::locale::Catalogue;
use systemprompt_ui_views::components::toast::ToastSpec;
use systemprompt_ui_views::scheduled::credentials::CredentialHealth;
use systemprompt_ui_views::scheduled::form::{
    FolderAsk, FormAgent, FormChoices, FormCredential, OptionIntent, RoutineDraft, RoutineForm,
    RoutineWhen,
};
use systemprompt_ui_views::transcript::RowRef;

use super::super::LiveApp;
use super::super::platform_requests::choose_folder;
use super::super::toasts::words::HostWords;
use super::convert::{definition_of, draft_of, schedule_fault};
use super::intents::{fresh_id, id_of, send};
use super::port::refuse;
use crate::platform::folder_picker::FolderRequest;

// Why: the zone a new routine starts in; the form's zone picker changes it.
const ZONE: &str = "UTC";

fn now_s() -> f64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0.0, |d| d.as_secs_f64())
}

// Why: an open form checks a once routine's moment against now and
// previews the next runs from it, and offers the agents read since it
// opened; the host's poll keeps both current, and the section in the
// app's language.
pub(crate) fn follow(app: &mut LiveApp, now: DateTime<Utc>) {
    let locale = app.locale;
    app.scheduled.locale = locale;
    app.scheduled.credentials.locale = locale;
    let agents = app.scheduled.form.is_some().then(|| agents(app));
    if let (Some(form), Some(agents)) = (app.scheduled.form.as_mut(), agents) {
        form.now = now;
        form.locale = locale;
        if form.choices.agents != agents {
            form.choices.agents = agents;
        }
    }
    follow_folder(app);
}

// Why: a folder the form asked for is asked of the system's dialog once,
// and its answer, when the dialog closes, is handed to the form.
fn follow_folder(app: &mut LiveApp) {
    let Some(form) = app.scheduled.form.as_ref() else {
        return;
    };
    let ask = form.options.folder_ask;
    let start = form.options.folder.clone().map(PathBuf::from);
    if app.platform.choosing {
        return;
    }
    match ask {
        FolderAsk::Wanted => {
            let title = HostWords::ChooseFolder.text(app.locale).to_owned();
            choose_folder(app, FolderRequest { title, start });
            if let Some(form) = app.scheduled.form.as_mut() {
                form.options.folder_ask = FolderAsk::Open;
            }
        },
        FolderAsk::Open => {
            let chosen = app.platform.folder.take().and_then(Result::ok).flatten();
            let path = chosen.map(|p| p.display().to_string());
            if let Some(form) = app.scheduled.form.as_mut() {
                form.update_option(OptionIntent::FolderChosen(path));
            }
        },
        FolderAsk::Idle => {},
    }
}

pub(super) fn toast(app: &mut LiveApp, title: ScheduledNoticeTitle, problem: ScheduledProblem) {
    let locale = app.locale;
    let spec =
        ToastSpec::new(Tone::Warning, title.words().text(locale)).description(problem.text(locale));
    app.toast_at(spec, None, now_s());
}

// Why: the notice the section left over a change that did not go through,
// shown as this window shows one: a toast.
pub(super) fn toast_notice(app: &mut LiveApp) {
    if let Some(ScheduledNotice { title, problem }) = app.scheduled.notice.take() {
        toast(app, title, problem);
    }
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
            .credentials
            .items
            .iter()
            .filter(|held| !held.managed)
            .map(|held| FormCredential {
                name: held.name.clone(),
                kind: held.kind,
                health: CredentialHealth::Ready,
                attached: attached.contains(&held.name),
            })
            .collect(),
        cloud: app.scheduled.cloud.clone(),
        max_rows: 0,
        options: super::form_options::choices(
            app.scheduled
                .credentials
                .items
                .iter()
                .filter(|held| !held.managed)
                .map(|held| held.name.clone())
                .collect(),
        ),
    }
}

fn form_on(app: &LiveApp, at: Option<&RowRef>) -> Option<RoutineForm> {
    let Some(at) = at else {
        let spread = app
            .scheduled_source
            .store
            .as_ref()
            .map_or(0, |s| s.routines.len());
        return Some(RoutineForm::create(
            choices(app, &[]),
            ZONE,
            Utc::now(),
            spread,
        ));
    };
    let draft = draft_of(&app.scheduled_source.stored(at)?.definition);
    let zone = match &draft.when {
        RoutineWhen::Cron { zone, .. } => zone.clone(),
        _ => ZONE.to_owned(),
    };
    let choices = choices(app, &draft.credentials);
    Some(RoutineForm::edit(&draft, choices, &zone, Utc::now()))
}

// Why: the form the section asked for, on a new routine or the one named;
// the agents it offers are read if this window has not read them yet.
pub(super) fn compose(app: &mut LiveApp, at: Option<RowRef>) {
    let Some(form) = form_on(app, at.as_ref()) else {
        return;
    };
    if app.settings.catalog.held.is_none() {
        app.read_catalog();
    }
    answer(
        app,
        ScheduledAnswer::Compose {
            editing: at,
            form: Box::new(form),
        },
    );
}

// Why: core's reading of the schedule is checked once more before the
// draft is kept; a new routine is given its id here.
pub(super) fn save(
    app: &mut LiveApp,
    ticket: Ticket,
    editing: Option<&RowRef>,
    draft: &RoutineDraft,
) {
    let base = editing
        .and_then(|at| app.scheduled_source.stored(at))
        .map(|s| s.definition.clone());
    let definition = definition_of(draft, base.as_ref());
    if let Some(fault) = schedule_fault(&definition) {
        return refuse(
            app,
            ScheduledAsked::Edit(ticket),
            ScheduledProblem::Schedule(fault),
        );
    }
    let Some(id) = editing.map_or_else(fresh_id, id_of) else {
        return refuse(app, ScheduledAsked::Edit(ticket), ScheduledProblem::Store);
    };
    app.scheduled_source.saving = Some((ticket, RowRef(id.to_string())));
    let edit = if editing.is_some() {
        LocalEdit::Update { id, definition }
    } else {
        LocalEdit::Create { id, definition }
    };
    send(app, ticket, edit);
}
