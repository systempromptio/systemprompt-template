//! The `DynWork` patches the desktop host carries: a model another client
//! commits clears the local choice (6), a conversation child keeps the
//! composer (7), the cloud provider is hidden, last and locked (10), and a
//! scheduled task reads by its latest run (11).

use systemprompt_engine::store::{Change, SessionId};
use systemprompt_models::session::Session;
use systemprompt_models::session::run::ModelSpec;
use systemprompt_routines::store::StoredRoutines;
use systemprompt_ui_views::pickers::PickerList;

use super::super::projects::home_relative;
use super::super::shell_reading::is_subagent;
use super::super::{Event, OpenSession};
use super::sessions::row;
use super::signed_in;

fn model(id: &str, provider: &str) -> ModelSpec {
    serde_json::from_value(serde_json::json!({
        "id": id, "name": id, "protocol": "messages",
        "provider": { "id": provider },
    }))
    .unwrap_or_else(|e| panic!("{e}"))
}

fn with_model(n: u64, model: Option<&str>) -> Session {
    let mut session = row(n, 1);
    session.model = model.map(str::to_owned);
    session
}

fn opened(app: &mut super::super::LiveApp, session: Session) -> SessionId {
    let mut open = OpenSession::new(session.id.clone());
    let id = session.id.clone();
    open.session = Some(session);
    open.loaded = true;
    app.open = Some(open);
    id
}

#[test]
fn patch_a_model_another_client_commits_clears_the_local_choice() {
    let mut app = signed_in();
    opened(&mut app, with_model(1, Some("sonnet")));
    app.model = Some("haiku".to_owned());
    app.on(Event::Changes(vec![Change::SessionUpdated(Box::new(
        with_model(1, Some("opus")),
    ))]));
    assert_eq!(app.model, None);
}

#[test]
fn patch_the_same_model_or_another_session_keeps_the_local_choice() {
    let mut app = signed_in();
    opened(&mut app, with_model(1, Some("sonnet")));
    app.model = Some("haiku".to_owned());
    app.on(Event::Changes(vec![
        Change::SessionUpdated(Box::new(with_model(1, Some("sonnet")))),
        Change::SessionUpdated(Box::new(with_model(2, Some("opus")))),
    ]));
    assert_eq!(app.model.as_deref(), Some("haiku"));
    app.on(Event::Changes(vec![Change::SessionUpdated(Box::new(
        with_model(1, Some("haiku")),
    ))]));
    assert_eq!(
        app.model.as_deref(),
        Some("haiku"),
        "this window's own send"
    );
}

#[test]
fn patch_a_conversation_child_is_not_a_subagent() {
    let root = row(1, 1);
    assert!(!is_subagent(&root));
    let mut child = row(2, 1);
    child.parent_id = Some(root.id);
    assert!(is_subagent(&child));
    child
        .metadata
        .insert("conversation".to_owned(), serde_json::Value::Bool(true));
    assert!(!is_subagent(&child));
}

#[test]
fn patch_the_cloud_provider_is_hidden_last_and_locks_its_chat() {
    let mut app = signed_in();
    app.on(Event::Models(vec![
        model("cloud", "dynwork-cloud"),
        model("sonnet", "anthropic"),
    ]));
    let order: Vec<&str> = app.models.iter().map(|m| m.id.as_str()).collect();
    assert_eq!(order, ["sonnet", "cloud"]);
    let PickerList::Ready(items) = app.model_list() else {
        panic!("the list is ready");
    };
    assert_eq!(items.len(), 1);
    assert!(!app.model_locked());
    assert!(app.composer_extras().model_chip);
    opened(&mut app, with_model(1, Some("cloud")));
    assert!(app.model_locked());
    assert!(!app.composer_extras().model_chip);
}

fn store(runs: &serde_json::Value) -> StoredRoutines {
    serde_json::from_value(serde_json::json!({
        "routines": [{
            "id": "rtn_morning", "updated": 0,
            "definition": {
                "name": "Morning digest", "enabled": true, "options": {},
                "instructions": { "kind": "prompt", "text": "Summarise the inbox" }
            }
        }],
        "runs": runs,
    }))
    .unwrap_or_else(|e| panic!("{e}"))
}

fn run(id: &str, state: &str, finished: i64, viewed: bool) -> serde_json::Value {
    serde_json::json!({
        "id": id, "routine": "rtn_morning", "trigger": "schedule",
        "title": "Morning digest", "state": state,
        "started": finished - 10, "finished": finished, "viewed": viewed,
    })
}

#[test]
fn patch_a_scheduled_task_reads_by_its_latest_run() {
    let mut app = signed_in();
    super::super::scheduled::on_event(
        &mut app,
        super::super::scheduled::ScheduledEvent::Read(Box::new(store(&serde_json::json!([
            run("task-old", "ok", 100, true),
            run("task-new", "failed", 200, false),
        ])))),
    );
    let rows = app.scheduled.shown();
    assert!(rows[0].unread);
    assert_eq!(
        rows[0].last.and_then(|l| l.state),
        Some(systemprompt_ui_views::scheduled::model::RoutineRunState::Failed)
    );
    let entry = super::super::scheduled::entry(&app).unwrap_or_else(|| panic!("the entry"));
    assert_eq!(entry.count, Some(1));
    super::super::scheduled::on_event(
        &mut app,
        super::super::scheduled::ScheduledEvent::Read(Box::new(store(&serde_json::json!([
            run("task-new", "ok", 200, true),
            run("task-old", "failed", 100, false),
        ])))),
    );
    assert!(!app.scheduled.shown()[0].unread);
    assert_eq!(
        super::super::scheduled::entry(&app).and_then(|e| e.count),
        None
    );
}

#[test]
fn patch_a_folder_under_home_reads_from_the_tilde() {
    let home = std::path::Path::new("/home/ada");
    assert_eq!(home_relative(home, Some(home)), "~");
    let under = home.join("work").join("acme");
    let said = home_relative(&under, Some(home));
    assert!(said.starts_with('~') && said.ends_with("acme"), "{said}");
    let elsewhere = std::path::Path::new("/srv/acme");
    assert_eq!(home_relative(elsewhere, Some(home)), "/srv/acme");
    assert_eq!(home_relative(&under, None), under.display().to_string());
}
