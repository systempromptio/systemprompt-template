//! Scheduled joined to the window: the list fills from the routines store, a
//! routine made through the form is kept and shows its next run, a schedule
//! core cannot read keeps the form open with its words, pause and resume and
//! delete are drawn at once and put back when the store refuses, a sync pass
//! merges what the instance sent, the credentials pane saves and grants, and
//! an edit made offline is kept in the store's outbox.

use std::collections::BTreeMap;

use systemprompt_routines::model::{
    OpenFields, RoutineCredential, RoutineDefinition, RoutineId, RoutineInstructions,
    RoutineSchedule,
};
use systemprompt_routines::store::{LocalEdit, StoredRoutines, apply_edit};
use systemprompt_ui_sections::scheduled::Ticket;
use systemprompt_ui_views::components::theme::rune::TextEdit;
use systemprompt_ui_views::frame::FrameIntent;
use systemprompt_ui_views::scheduled::ScheduledIntent;
use systemprompt_ui_views::scheduled::credentials::{
    CredentialKind, CredentialsIntent, CredentialsLoad, credentials_dispatch,
};
use systemprompt_ui_views::scheduled::form::{
    RoutineFormIntent, RoutineTrigger, dispatch, problems,
};
use systemprompt_ui_views::scheduled::model::{RoutineState, ScheduledLoad};
use systemprompt_ui_views::transcript::RowRef;

use super::super::scheduled::{
    ID, ScheduledEffect, ScheduledEvent, ScheduledPage, ScheduledProblem, intent,
};
use super::super::{Effect, Event, LiveApp, intents};
use super::signed_in;

const ROUTINE: &str = "rtn_morning";
const NOW: i64 = 1_767_225_600_000;

fn definition(name: &str) -> RoutineDefinition {
    RoutineDefinition {
        name: name.to_owned(),
        instructions: RoutineInstructions::Prompt {
            text: "Summarise the inbox".to_owned(),
        },
        agent: None,
        model: None,
        schedule: Some(RoutineSchedule {
            cron: "0 9 * * *".to_owned(),
            timezone: "UTC".to_owned(),
            starts: None,
            ends: None,
            max: None,
        }),
        enabled: true,
        options: BTreeMap::new(),
        template: None,
        once: None,
        event: None,
        check: None,
        retry: None,
        extra: OpenFields::new(),
    }
}

fn id(text: &str) -> RoutineId {
    RoutineId::try_new(text).unwrap_or_else(|e| panic!("{e}"))
}

fn store_with(names: &[(&str, &str)]) -> StoredRoutines {
    let mut store = StoredRoutines::default();
    for (key, name) in names {
        let edit = LocalEdit::Create {
            id: id(key),
            definition: definition(name),
        };
        apply_edit(&mut store, edit, NOW, None).unwrap_or_else(|e| panic!("{e}"));
    }
    store
}

fn scheduled_effects(app: &mut LiveApp) -> Vec<ScheduledEffect> {
    app.take_effects()
        .into_iter()
        .filter_map(|e| match e {
            Effect::Scheduled(effect) => Some(effect),
            _ => None,
        })
        .collect()
}

fn heard(app: &mut LiveApp, event: ScheduledEvent) {
    app.on(Event::Scheduled(event));
}

fn opened(store: StoredRoutines) -> LiveApp {
    let mut app = signed_in();
    intents::frame(&mut app, FrameIntent::OpenDestination(ID.to_owned()));
    let asked = scheduled_effects(&mut app);
    assert!(
        asked.iter().any(|e| matches!(e, ScheduledEffect::Read)),
        "{asked:?}"
    );
    assert!(
        asked.iter().any(|e| matches!(e, ScheduledEffect::Watch)),
        "{asked:?}"
    );
    heard(&mut app, ScheduledEvent::Read(Box::new(store)));
    app
}

fn row(at: &str) -> RowRef {
    RowRef(at.to_owned())
}

fn state_of(app: &LiveApp, at: &str) -> Option<RoutineState> {
    app.scheduled
        .shown()
        .into_iter()
        .find(|r| r.id.0 == at)
        .map(|r| r.state)
}

fn edit_of(asked: &[ScheduledEffect]) -> (Ticket, LocalEdit) {
    asked
        .iter()
        .find_map(|e| match e {
            ScheduledEffect::Edit { ticket, edit } => Some((*ticket, (**edit).clone())),
            _ => None,
        })
        .unwrap_or_else(|| panic!("no edit was sent: {asked:?}"))
}

#[test]
fn the_list_fills_from_the_store_with_its_next_run() {
    let app = opened(store_with(&[(ROUTINE, "Morning brief")]));
    assert!(app.destinations().iter().any(|d| d.id == ID && d.selected));
    let list = app.scheduled.list();
    assert_eq!(list.load, ScheduledLoad::Ready);
    assert_eq!(list.rows.len(), 1);
    assert_eq!(list.rows[0].name, "Morning brief");
    assert_eq!(list.rows[0].state, RoutineState::Active);
    assert!(list.rows[0].next.is_some(), "{:?}", list.rows[0]);
}

#[test]
fn a_routine_made_in_the_form_is_kept_and_shows_its_next_run() {
    let mut app = opened(StoredRoutines::default());
    intent(&mut app, ScheduledIntent::NewTask);
    assert_eq!(app.scheduled.page, ScheduledPage::Form);
    scheduled_effects(&mut app);
    let Some(form) = app.scheduled.form.as_mut() else {
        panic!("the form did not open");
    };
    form.name = TextEdit::new("Weekly digest");
    form.prompt = TextEdit::new("Write the digest");
    form.trigger = RoutineTrigger::Cron;
    form.cron = TextEdit::new("30 8 * * 1");
    // Why: a local task runs in a folder the person chose.
    form.options.folder = Some("/work".to_owned());
    dispatch(&mut app, RoutineFormIntent::Save);
    let (ticket, edit) = edit_of(&scheduled_effects(&mut app));
    let LocalEdit::Create {
        id: made,
        definition,
    } = &edit
    else {
        panic!("a create was expected: {edit:?}");
    };
    assert_eq!(
        definition.schedule.as_ref().map(|s| s.cron.as_str()),
        Some("30 8 * * 1")
    );
    let made = made.clone();
    let mut store = StoredRoutines::default();
    apply_edit(&mut store, edit, NOW, None).unwrap_or_else(|e| panic!("{e}"));
    heard(
        &mut app,
        ScheduledEvent::Edited {
            ticket,
            result: Ok(()),
        },
    );
    heard(&mut app, ScheduledEvent::Read(Box::new(store)));
    assert_eq!(
        app.scheduled.page,
        ScheduledPage::Detail(RowRef(made.to_string()))
    );
    assert!(app.scheduled.form.is_none());
    let rows = app.scheduled.shown();
    assert_eq!(rows.len(), 1);
    assert!(rows[0].next.is_some());
}

#[test]
fn a_schedule_that_never_comes_round_keeps_the_form_with_its_words() {
    let mut app = opened(StoredRoutines::default());
    intent(&mut app, ScheduledIntent::NewTask);
    scheduled_effects(&mut app);
    let Some(form) = app.scheduled.form.as_mut() else {
        panic!("the form did not open");
    };
    form.name = TextEdit::new("Leap day");
    form.prompt = TextEdit::new("Check");
    form.trigger = RoutineTrigger::Cron;
    form.cron = TextEdit::new("0 0 31 2 *");
    dispatch(&mut app, RoutineFormIntent::Save);
    let asked = scheduled_effects(&mut app);
    assert!(
        !asked
            .iter()
            .any(|e| matches!(e, ScheduledEffect::Edit { .. })),
        "{asked:?}"
    );
    let Some(form) = app.scheduled.form.as_ref() else {
        panic!("the form closed");
    };
    assert!(
        form.fault.as_deref().is_some_and(|w| w.contains("never")) || !problems(form).is_empty(),
        "{:?}",
        form.fault
    );
    assert!(!form.saving);
}

#[test]
fn pause_is_drawn_at_once_and_put_back_when_the_store_refuses() {
    let mut app = opened(store_with(&[(ROUTINE, "Morning brief")]));
    intent(&mut app, ScheduledIntent::Pause(row(ROUTINE)));
    assert_eq!(state_of(&app, ROUTINE), Some(RoutineState::Paused));
    let (ticket, edit) = edit_of(&scheduled_effects(&mut app));
    assert!(matches!(edit, LocalEdit::Pause { .. }));
    let toasts = app.toasts.queue.len();
    heard(
        &mut app,
        ScheduledEvent::Edited {
            ticket,
            result: Err(ScheduledProblem::Store),
        },
    );
    assert_eq!(state_of(&app, ROUTINE), Some(RoutineState::Active));
    assert_eq!(app.toasts.queue.len(), toasts + 1);
}

#[test]
fn resume_is_kept_once_the_store_reads_it_back() {
    let mut store = store_with(&[(ROUTINE, "Morning brief")]);
    apply_edit(&mut store, LocalEdit::Pause { id: id(ROUTINE) }, NOW, None)
        .unwrap_or_else(|e| panic!("{e}"));
    let mut app = opened(store.clone());
    assert_eq!(state_of(&app, ROUTINE), Some(RoutineState::Paused));
    intent(&mut app, ScheduledIntent::Resume(row(ROUTINE)));
    assert_eq!(state_of(&app, ROUTINE), Some(RoutineState::Active));
    let (ticket, edit) = edit_of(&scheduled_effects(&mut app));
    apply_edit(&mut store, edit, NOW, None).unwrap_or_else(|e| panic!("{e}"));
    heard(
        &mut app,
        ScheduledEvent::Edited {
            ticket,
            result: Ok(()),
        },
    );
    assert_eq!(state_of(&app, ROUTINE), Some(RoutineState::Active));
    heard(&mut app, ScheduledEvent::Read(Box::new(store)));
    assert_eq!(state_of(&app, ROUTINE), Some(RoutineState::Active));
    assert_eq!(app.scheduled.optimism.len(), 0);
}

#[test]
fn a_delete_waits_for_its_confirm_and_comes_back_when_refused() {
    let mut app = opened(store_with(&[(ROUTINE, "Morning brief")]));
    intent(&mut app, ScheduledIntent::AskDelete(row(ROUTINE)));
    assert!(app.scheduled.confirm.is_some());
    assert_eq!(scheduled_effects(&mut app).len(), 0);
    assert_eq!(app.scheduled.shown().len(), 1);
    intent(&mut app, ScheduledIntent::ConfirmDelete);
    assert!(app.scheduled.confirm.is_none());
    assert_eq!(app.scheduled.shown().len(), 0);
    let (ticket, edit) = edit_of(&scheduled_effects(&mut app));
    assert!(matches!(edit, LocalEdit::Remove { .. }));
    heard(
        &mut app,
        ScheduledEvent::Edited {
            ticket,
            result: Err(ScheduledProblem::Detached),
        },
    );
    assert_eq!(app.scheduled.shown().len(), 1);
}

#[test]
fn a_sync_pass_on_retry_merges_what_the_instance_sent() {
    let mut app = opened(store_with(&[(ROUTINE, "Morning brief")]));
    intent(&mut app, ScheduledIntent::Retry);
    let asked = scheduled_effects(&mut app);
    assert!(
        asked.iter().any(|e| matches!(e, ScheduledEffect::Sync)),
        "{asked:?}"
    );
    heard(&mut app, ScheduledEvent::Synced(Ok(false)));
    assert!(
        scheduled_effects(&mut app)
            .iter()
            .any(|e| matches!(e, ScheduledEffect::Read))
    );
    let merged = store_with(&[(ROUTINE, "Morning brief"), ("rtn_shared", "Team standup")]);
    heard(&mut app, ScheduledEvent::Read(Box::new(merged)));
    let names: Vec<String> = app.scheduled.shown().into_iter().map(|r| r.name).collect();
    assert_eq!(names, ["Morning brief", "Team standup"]);
}

#[test]
fn the_credentials_pane_saves_and_grants_through_the_store() {
    let mut app = opened(store_with(&[(ROUTINE, "Morning brief")]));
    intent(&mut app, ScheduledIntent::NewTask);
    dispatch(&mut app, RoutineFormIntent::ManageCredentials);
    assert_eq!(app.scheduled.page, ScheduledPage::Credentials);
    assert!(
        scheduled_effects(&mut app)
            .iter()
            .any(|e| matches!(e, ScheduledEffect::Credentials))
    );
    let held = RoutineCredential {
        name: "deploy-key".to_owned(),
        kind: "generic".to_owned(),
        cloud: false,
    };
    heard(&mut app, ScheduledEvent::Credentials(Ok(vec![held])));
    assert_eq!(app.scheduled.credentials.load, CredentialsLoad::Ready);
    assert_eq!(app.scheduled.credentials.items.len(), 1);
    credentials_dispatch(&mut app, CredentialsIntent::OpenAdd);
    credentials_dispatch(
        &mut app,
        CredentialsIntent::PickKind(CredentialKind::Generic),
    );
    app.scheduled.credentials.label = TextEdit::new("api-token");
    app.scheduled.credentials.secret = TextEdit::new("s3cr3t-value");
    credentials_dispatch(&mut app, CredentialsIntent::Save);
    let asked = scheduled_effects(&mut app);
    assert!(asked.iter().any(|e| matches!(
        e,
        ScheduledEffect::SaveCredential(save) if save.name == "api-token" && save.value.expose() == "s3cr3t-value"
    )), "{asked:?}");
    assert_eq!(app.scheduled.credentials.secret.text, "");
    heard(&mut app, ScheduledEvent::CredentialSaved(Ok(())));
    assert!(!app.scheduled.credentials.adding);
    assert!(
        scheduled_effects(&mut app)
            .iter()
            .any(|e| matches!(e, ScheduledEffect::Credentials))
    );
    credentials_dispatch(&mut app, CredentialsIntent::OpenGrant(row("deploy-key")));
    credentials_dispatch(&mut app, CredentialsIntent::GrantTo(row(ROUTINE)));
    let (_, edit) = edit_of(&scheduled_effects(&mut app));
    let LocalEdit::Update { definition, .. } = edit else {
        panic!("a grant is an update: {edit:?}");
    };
    let variables = definition
        .options
        .get("envCredentials")
        .map(ToString::to_string);
    assert!(variables.is_some_and(|v| v.contains("deploy-key")));
}

#[test]
fn an_edit_made_offline_is_kept_in_the_outbox() {
    let mut store = store_with(&[(ROUTINE, "Morning brief")]);
    let mut app = opened(store.clone());
    heard(&mut app, ScheduledEvent::Synced(Ok(true)));
    assert_eq!(app.scheduled.list().load, ScheduledLoad::Offline);
    intent(&mut app, ScheduledIntent::Pause(row(ROUTINE)));
    let (ticket, edit) = edit_of(&scheduled_effects(&mut app));
    apply_edit(&mut store, edit, NOW, None).unwrap_or_else(|e| panic!("{e}"));
    heard(
        &mut app,
        ScheduledEvent::Edited {
            ticket,
            result: Ok(()),
        },
    );
    heard(&mut app, ScheduledEvent::Read(Box::new(store)));
    assert_eq!(state_of(&app, ROUTINE), Some(RoutineState::Paused));
    assert_eq!(app.scheduled.list().load, ScheduledLoad::Offline);
    let pending = app
        .scheduled_source
        .store
        .as_ref()
        .map_or(0, |s| s.outbox().len());
    assert!(pending >= 2, "{pending}");
}
