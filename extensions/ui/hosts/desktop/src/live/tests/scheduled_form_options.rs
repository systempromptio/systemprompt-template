//! The routine form's options reach the store: a folder chosen through the
//! system's dialog, the permissions, notifications, a connector, a secret
//! as a variable and retry, written into the definition the save sends.

use std::path::PathBuf;

use chrono::Utc;
use serde_json::Value;
use systemprompt_routines::store::LocalEdit;
use systemprompt_ui_views::components::theme::rune::TextEdit;
use systemprompt_ui_views::frame::FrameIntent;
use systemprompt_ui_views::scheduled::ScheduledIntent;
use systemprompt_ui_views::scheduled::form::{
    FolderAsk, Notify, OptionIntent as O, Permission, RoutineFormIntent as I, dispatch,
};

use super::super::scheduled::{ID, ScheduledEffect, follow_form, intent};
use super::super::{Effect, LiveApp, intents};
use super::signed_in;

fn opened() -> LiveApp {
    let mut app = signed_in();
    intents::frame(&mut app, FrameIntent::OpenDestination(ID.to_owned()));
    intent(&mut app, ScheduledIntent::NewTask);
    let Some(form) = app.scheduled.form.as_mut() else {
        panic!("the form opens");
    };
    form.name = TextEdit::new("Nightly triage");
    form.prompt = TextEdit::new("Triage the new issues.");
    app
}

fn folder_ask(app: &LiveApp) -> Option<FolderAsk> {
    app.scheduled.form.as_ref().map(|f| f.options.folder_ask)
}

#[test]
fn a_folder_is_asked_of_the_dialog_and_its_answer_reaches_the_form() {
    let mut app = opened();
    dispatch(&mut app, I::Option(O::ChooseFolder));
    assert_eq!(folder_ask(&app), Some(FolderAsk::Wanted));
    follow_form(&mut app, Utc::now());
    assert_eq!(folder_ask(&app), Some(FolderAsk::Open));
    assert!(app.platform.choosing);
    app.platform.choosing = false;
    app.platform.folder = Some(Ok(Some(PathBuf::from("/work/repo"))));
    follow_form(&mut app, Utc::now());
    assert_eq!(folder_ask(&app), Some(FolderAsk::Idle));
    let folder = app
        .scheduled
        .form
        .as_ref()
        .and_then(|f| f.options.folder.clone());
    assert_eq!(folder.as_deref(), Some("/work/repo"));
}

#[test]
fn saving_writes_the_options_into_the_definition_sent_to_the_store() {
    let mut app = opened();
    for option in [
        O::FolderChosen(Some("/work/repo".to_owned())),
        O::SetPermission(Permission::Bypass),
        O::SetNotify(Notify::Every),
        O::AddConnector,
        O::ConnectorSecret(0, Some("linear-token".to_owned())),
        O::AddVariable,
        O::VariableSecret(0, Some("github".to_owned())),
        O::ToggleRetry,
    ] {
        dispatch(&mut app, I::Option(option));
    }
    if let Some(form) = app.scheduled.form.as_mut() {
        form.options.connectors[0].name = TextEdit::new("linear");
        form.options.connectors[0].url = TextEdit::new("https://mcp.linear.app/sse");
        form.options.variables[0].name = TextEdit::new("API_TOKEN");
    }
    drop(app.take_effects());
    dispatch(&mut app, I::Save);
    let sent = app.take_effects().into_iter().find_map(|e| match e {
        Effect::Scheduled(ScheduledEffect::Edit { edit, .. }) => match *edit {
            LocalEdit::Create { definition, .. } => Some(definition),
            _ => None,
        },
        _ => None,
    });
    let Some(definition) = sent else {
        panic!("the save sends a new routine to the store");
    };
    let options = &definition.options;
    assert_eq!(options.get("folder"), Some(&Value::from("/work/repo")));
    assert_eq!(options.get("permissions"), Some(&Value::from("bypass")));
    assert_eq!(options.get("notify"), Some(&Value::from("every")));
    let servers = options.get("servers").and_then(Value::as_array);
    assert_eq!(
        servers.and_then(|s| s.first()).and_then(|s| s.get("name")),
        Some(&Value::from("linear"))
    );
    let variables = options.get("envCredentials").and_then(Value::as_object);
    assert_eq!(
        variables.and_then(|v| v.get("API_TOKEN")),
        Some(&Value::from("github"))
    );
    assert_eq!(
        definition.retry.map(|r| (r.attempts, r.minutes)),
        Some((3, 10))
    );
}
