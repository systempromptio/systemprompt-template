//! The whole-window places: Scheduled listing a dozen routines, one open
//! and the new routine's form; the knowledge base; remote control showing a
//! pairing code; and the instances page.

use serde_json::{Value, json};
use systemprompt_ui_desktop::live::knowledge::{self, KnowledgeEvent};
use systemprompt_ui_desktop::live::scheduled::{self, ScheduledEvent};
use systemprompt_ui_desktop::live::{Event, LiveApp, accounts, remote};
use systemprompt_ui_views::scheduled::ScheduledIntent;
use systemprompt_ui_views::transcript::RowRef;

use super::super::states::decode;
use super::super::{Observed, SceneError, settled, signed_in};

const ROUTINES: [(&str, Option<&str>, bool); 12] = [
    ("Morning digest", Some("0 8 * * 1-5"), true),
    ("Weekly governance report", Some("0 9 * * 1"), true),
    ("Tidy stale branches", Some("30 18 * * 5"), false),
    (
        "Summarise every customer interview from the Rotterdam and Utrecht visits into one brief",
        Some("0 7 * * *"),
        true,
    ),
    ("Release notes", None, true),
    ("Q3", Some("0 0 1 */3 *"), true),
    ("Check the nightly export", Some("15 2 * * *"), true),
    ("Pricing page review", Some("0 10 1 * *"), false),
    ("Inbox zero", Some("0 17 * * 1-5"), true),
    ("Flaky test sweep", Some("0 6 * * 2"), true),
    ("Onboarding checklist refresh", None, false),
    ("Retro prep", Some("0 15 * * 5"), true),
];

fn routine_id(n: usize) -> String {
    format!("rtn_page_{n:02}")
}

fn routine(n: usize, (name, cron, enabled): (&str, Option<&str>, bool)) -> Value {
    let schedule = cron.map(|cron| json!({ "cron": cron, "timezone": "Europe/Amsterdam" }));
    json!({
        "id": routine_id(n),
        "updated": 0,
        "definition": {
            "name": name,
            "enabled": enabled,
            "options": {},
            "schedule": schedule,
            "instructions": { "kind": "prompt", "text": format!("Run {name} for the project") }
        }
    })
}

fn listed(o: &Observed) -> Result<LiveApp, SceneError> {
    let mut app = signed_in(o)?;
    scheduled::open(&mut app);
    if !scheduled::is_open(&app) {
        return Err(SceneError::Unmet("Scheduled did not open"));
    }
    let routines: Vec<Value> = ROUTINES
        .iter()
        .enumerate()
        .map(|(n, r)| routine(n, *r))
        .collect();
    let store = decode(json!({ "routines": routines, "runs": [] }))?;
    app.on(Event::Scheduled(ScheduledEvent::Read(store)));
    Ok(app)
}

pub(super) fn scheduled_list(o: &Observed) -> Result<LiveApp, SceneError> {
    listed(o).map(settled)
}

pub(super) fn scheduled_detail(o: &Observed) -> Result<LiveApp, SceneError> {
    let mut app = listed(o)?;
    scheduled::intent(&mut app, ScheduledIntent::Open(RowRef(routine_id(1))));
    Ok(settled(app))
}

pub(super) fn scheduled_form(o: &Observed) -> Result<LiveApp, SceneError> {
    let mut app = listed(o)?;
    scheduled::intent(&mut app, ScheduledIntent::NewTask);
    if app.scheduled.form.is_none() {
        return Err(SceneError::Unmet("the routine form did not open"));
    }
    Ok(settled(app))
}

pub(super) fn knowledge(o: &Observed) -> Result<LiveApp, SceneError> {
    let mut app = signed_in(o)?;
    knowledge::open(&mut app);
    if !knowledge::is_open(&app) {
        return Err(SceneError::Unmet("the knowledge base did not open"));
    }
    let tree = decode(json!({ "spaces": [] }))?;
    app.on(Event::Knowledge(KnowledgeEvent::Tree(Ok(tree))));
    Ok(settled(app))
}

// Why: remote control switched on, connected to the relay and showing a
// fresh pairing code, as the desk's view reads after Pair a phone.
pub(super) fn remote_pairing(o: &Observed) -> Result<LiveApp, SceneError> {
    let mut app = signed_in(o)?;
    remote::open(&mut app);
    if !remote::is_open(&app) {
        return Err(SceneError::Unmet("remote control did not open"));
    }
    let now = chrono::Utc::now().timestamp_millis();
    app.remote.heard = true;
    app.remote.now_ms = now;
    app.remote.view.enabled = true;
    app.remote.view.confirmed = true;
    app.remote.view.status = decode(json!("connected"))?;
    app.remote.view.instance = Some("acme.example".to_owned());
    app.remote.view.pairing = Some(decode(json!({
        "qr": "systemprompt://pair/acme.example/7f3a9c2e4b1d",
        "expires_ms": u64::try_from(now).unwrap_or_default() + 120_000
    }))?);
    Ok(settled(app))
}

pub(super) fn accounts(o: &Observed) -> Result<LiveApp, SceneError> {
    let mut app = signed_in(o)?;
    accounts::open(&mut app);
    if !accounts::is_open(&app) {
        return Err(SceneError::Unmet("the instances page did not open"));
    }
    // Why: the reading holds the instances already; the page pictured as
    // a skeleton was the fixture never marking the ledger heard.
    app.instances.loaded = true;
    Ok(settled(app))
}
