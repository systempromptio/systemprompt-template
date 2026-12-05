//! The phase proof: a phone and a desktop paired through the relay's real
//! socket loop on a loopback port.
//!
//! The desktop is the remote control member over a real engine
//! whose model is a script; the phone is `RemoteControl` over
//! `RelayDesktopLink` and `WebRelay`. The phone lists the desktop's
//! sessions, opens one and prompts it; the desktop's run asks a question, the
//! phone answers it, and the run ends.

use std::sync::Arc;

use serde_json::{Value, json};
use systemprompt::identifiers::engine::{QuestionId, SessionId};
use systemprompt_mobile::{
    MemoryDesktopVault, RelayDesktopLink, RemoteControl, RemotePhase, WebRelay,
    read_desktop_pairing,
};
use systemprompt_relay::RelayLimits;

use crate::remote::phase_support::{
    Desktop, ScriptedModel, protocol, text_reply, tool_reply, until,
};
use crate::remote::relay_served::serve;

fn now_ms() -> i64 {
    chrono::Utc::now().timestamp_millis()
}

fn question() -> Value {
    json!({"questions": [{
        "question": "Publish the notes now?",
        "header": "Publish",
        "options": [
            {"label": "Yes", "description": "Publish them today."},
            {"label": "No", "description": "Keep them as a draft."}
        ]
    }]})
}

// Why: the phone shows a pending question as a block whose `formID` is the
// engine's question id; it is looked up in the session view as the app sees it.
fn pending_form(control: &RemoteControl, session: &SessionId) -> Option<String> {
    let view = serde_json::to_value(control.session(session.clone())?).ok()?;
    find_form(&view)
}

fn find_form(value: &Value) -> Option<String> {
    match value {
        Value::Object(map) => map
            .get("formID")
            .and_then(Value::as_str)
            .map(str::to_owned)
            .or_else(|| map.values().find_map(find_form)),
        Value::Array(items) => items.iter().find_map(find_form),
        _ => None,
    }
}

fn shows(control: &RemoteControl, session: &SessionId, text: &str) -> bool {
    control
        .session(session.clone())
        .and_then(|view| serde_json::to_string(&view).ok())
        .is_some_and(|json| json.contains(text))
}

fn sent_text(model: &ScriptedModel, text: &str) -> bool {
    model
        .sent()
        .iter()
        .any(|body| body.to_string().contains(text))
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_phone_drives_a_desktop_session_through_the_relay_and_answers_its_question() {
    let served = serve(&["ada"], RelayLimits::default()).await;
    let instance = format!("http://{}", served.addr);
    let model = ScriptedModel::with(vec![
        tool_reply("call_1", "question", &question()),
        text_reply("Published the release notes."),
    ]);
    let desktop = Desktop::start(&instance, served.desktop_token("ada"), Arc::clone(&model)).await;

    let shown = desktop.handle.pair().await.expect("a pairing code");
    let pairing = read_desktop_pairing(&shown.qr, &protocol(), now_ms()).expect("the code reads");
    assert!(pairing.claims_a_relay_device());
    let link = RelayDesktopLink::new(
        Arc::new(WebRelay),
        Arc::new(MemoryDesktopVault::default()),
        protocol(),
    );
    let control = RemoteControl::new(Arc::new(link), false);
    control
        .pair(pairing, "Pixel".to_owned())
        .await
        .expect("the phone pairs");
    assert_eq!(control.state().phase, RemotePhase::Connected);
    until(|| desktop.handle.view().phones.len() == 1).await;

    let wanted = desktop.session.id.as_str().to_owned();
    until(|| {
        let state = control.state();
        state.desktop == "Studio" && state.sessions.iter().any(|row| row.id == wanted)
    })
    .await;
    let row = control
        .state()
        .sessions
        .into_iter()
        .find(|row| row.id == wanted)
        .expect("the desktop's session is listed");
    assert_eq!(row.title, "Release notes");
    let session = SessionId::parse(&row.id).expect("an engine session id");

    control
        .open(session.clone())
        .await
        .expect("the session opens");
    control
        .prompt(session.clone(), "Draft the release notes".to_owned())
        .await
        .expect("the prompt is admitted");

    until(|| sent_text(&model, "Draft the release notes")).await;
    until(|| desktop.engine.pending_questions().len() == 1).await;
    until(|| pending_form(&control, &session).is_some()).await;
    let form = pending_form(&control, &session).expect("a pending question");
    assert_eq!(form, desktop.engine.pending_questions()[0].id.as_str());
    assert!(shows(&control, &session, "Publish the notes now?"));

    let question = QuestionId::parse(&form).expect("an engine question id");
    control
        .answer(question, vec![vec!["Yes".to_owned()]])
        .await
        .expect("the answer is taken");

    until(|| desktop.engine.pending_questions().is_empty()).await;
    until(|| model.sent().len() == 2).await;
    until(|| shows(&control, &session, "Published the release notes.")).await;
    until(|| {
        desktop.engine.status(&desktop.session.id) == systemprompt::engine::run::RunStatus::Idle
    })
    .await;
    assert!(sent_text(&model, "Yes"));
    let stored = desktop.engine.messages(&desktop.session.id).await.unwrap();
    assert!(stored.len() >= 2, "the prompt and the reply are stored");
}
