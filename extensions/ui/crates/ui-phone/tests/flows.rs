// Flows against core's scripted instance: the phone signs in by the browser,
// trusts the instance's key, lands on home with the admitted features, and
// then decides an approval and follows a run, all through the shell's
// presses and the live client, with no unscripted request.

use std::io::{Read, Write};
use std::net::TcpStream;
use std::sync::Arc;
use std::time::Duration;

use chrono::{TimeDelta, Utc};
use systemprompt_identifiers::{AgentName, CallId, ContextId, TaskId};
use systemprompt_mobile::{
    App, AppBuild, AppFacts, CleartextPolicy, MobilePlatform, SignInOptions,
};
use systemprompt_models::agui::AgUiEventBuilder;
use systemprompt_models::sessions::{
    ApprovalSession, ApprovalView, ExecutionMode, SessionProvenance, SessionState, SessionSummary,
    TurnIndex,
};
use systemprompt_scripted_instance::{ApprovalScript, ScriptedInstance, SessionScript};
use systemprompt_ui_phone::components::theme::rune::{Env, Runtime, TextEdit};
use systemprompt_ui_phone::model::SignInStage;
use systemprompt_ui_phone::{Client, Destination, MemoryPlatform, PhoneState, Screen, view};

use crate::support::{COMPACT, has, tap};

const AGENT: &str = "scripted-agent";

fn agent() -> AgentName {
    AgentName::try_new(AGENT).expect("an agent name")
}

fn approval() -> ApprovalView {
    let now = Utc::now();
    ApprovalView {
        call_id: CallId::generate(),
        session: Some(ApprovalSession {
            context_id: ContextId::generate(),
            agent: agent(),
            mode: ExecutionMode::Remote,
            provenance: SessionProvenance::Instance,
        }),
        target: None,
        session_allow: true,
        input_hash: String::new(),
        rule: None,
        tool: "edit".to_owned(),
        summary: "Edit src/lib.rs".to_owned(),
        widening: None,
        requested_at: now - TimeDelta::minutes(5),
        expires_at: now + TimeDelta::minutes(30),
    }
}

fn session() -> (ContextId, SessionScript) {
    session_in(SessionState::Running)
}

pub(crate) fn session_in(state: SessionState) -> (ContextId, SessionScript) {
    let at = Utc::now() - TimeDelta::minutes(1);
    let context = ContextId::generate();
    let summary = SessionSummary {
        context_id: context.clone(),
        title: "Fix the build".to_owned(),
        agent: agent(),
        mode: ExecutionMode::Remote,
        provenance: SessionProvenance::Instance,
        state,
        pending_approvals: 0,
        archived: false,
        created_at: at,
        updated_at: at,
    };
    let message = systemprompt_identifiers::MessageId::generate();
    let script = SessionScript::new(summary)
        .event(TurnIndex(0), AgUiEventBuilder::step_started("plan"))
        .event(
            TurnIndex(0),
            AgUiEventBuilder::text_message_start(
                message.clone(),
                systemprompt_models::agui::MessageRole::Assistant,
            ),
        )
        .event(
            TurnIndex(0),
            AgUiEventBuilder::text_message_content(message.clone(), "Done"),
        )
        .event(TurnIndex(0), AgUiEventBuilder::text_message_end(message))
        .event(
            TurnIndex(0),
            AgUiEventBuilder::run_finished(context.clone(), TaskId::generate(), None),
        );
    (context, script)
}

pub(crate) fn phone(instance: &ScriptedInstance) -> (Runtime<PhoneState>, Arc<MemoryPlatform>) {
    phone_on(instance, Arc::new(MemoryPlatform::default()))
}

// A phone on a device of the test's choosing.
pub(crate) fn phone_on(
    instance: &ScriptedInstance,
    platform: Arc<MemoryPlatform>,
) -> (Runtime<PhoneState>, Arc<MemoryPlatform>) {
    systemprompt_ui_phone::entry::install_theme();
    let data = std::env::temp_dir().join(format!(
        "systemprompt-ui-phone-flows-{}-{}",
        std::process::id(),
        instance.addr().port()
    ));
    let app = App::with_data_dir(
        AppFacts {
            app_id: "io.systemprompt.mobile".to_owned(),
            app_version: "1.0.0".to_owned(),
            platform: MobilePlatform::Ios,
            os_version: "26.3".to_owned(),
            cleartext: CleartextPolicy {
                build: AppBuild::Release,
                debug_hosts: Vec::new(),
            },
            product_features: Vec::new(),
            host: systemprompt_identifiers::HostId::new("harness"),
        },
        &data,
    )
    .expect("the app opens");
    let client = Client::new(
        app,
        Arc::<MemoryPlatform>::clone(&platform),
        SignInOptions {
            redirect: "http://127.0.0.1:47123/callback".to_owned(),
            device_name: Some("phone-1".to_owned()),
            managed: None,
            person: None,
        },
    );
    let state = PhoneState::new(COMPACT, client);
    let mut rt = Runtime::new(state, view::view, COMPACT, Env::new(false, 2.0));
    rt.poll = Some(|state, _, tx| state.poll(tx));
    rt.frame(0.0);
    (rt, platform)
}

// Frames until `done` holds, at most ten seconds.
#[expect(
    clippy::future_not_send,
    reason = "the test drives its runtime on one thread"
)]
pub(crate) async fn until(
    rt: &mut Runtime<PhoneState>,
    what: &str,
    done: impl Fn(&PhoneState) -> bool,
) {
    for _ in 0..1000 {
        rt.frame(1.0 / 60.0);
        if done(&rt.state) {
            return;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    panic!(
        "never reached: {what}; at {:?} with {:?}",
        rt.state.routes, rt.state.signin
    );
}

// What the browser sheet does: follow the sign-in address to its redirect.
fn browse(url: &str) -> String {
    let rest = url.strip_prefix("http://").expect("a loopback address");
    let (host, path) = rest
        .split_once('/')
        .map_or_else(|| (rest, "/".to_owned()), |(h, p)| (h, format!("/{p}")));
    let mut stream = TcpStream::connect(host).expect("the instance answers");
    write!(
        stream,
        "GET {path} HTTP/1.1\r\nHost: {host}\r\nConnection: close\r\n\r\n"
    )
    .expect("sent");
    let mut response = String::new();
    stream.read_to_string(&mut response).expect("read");
    response
        .lines()
        .find_map(|line| {
            let (name, value) = line.split_once(':')?;
            name.eq_ignore_ascii_case("location")
                .then(|| value.trim().to_owned())
        })
        .expect("the instance redirects back to the app")
}

#[expect(
    clippy::future_not_send,
    reason = "the test drives its runtime on one thread"
)]
pub(crate) async fn sign_in(
    rt: &mut Runtime<PhoneState>,
    platform: &MemoryPlatform,
    instance: &ScriptedInstance,
) {
    let address = instance.base_url().to_owned();
    until(rt, "the sign-in to open", |s| {
        s.client().is_some_and(Client::sign_in_open)
    })
    .await;
    rt.update(move |s, _| {
        s.address = TextEdit::new(address);
        s.submit_address();
    });
    until(rt, "the sign-in options", |s| {
        matches!(s.signin, SignInStage::Options { .. })
    })
    .await;
    tap(rt, "browser");
    until(rt, "the browser sheet", |_| !platform.opened().is_empty()).await;
    let redirect = browse(&platform.opened()[0]);
    rt.update(move |s, _| s.browser_returned(redirect));
    until(rt, "the key to trust", |s| {
        matches!(s.signin, SignInStage::Trust { .. })
    })
    .await;
    assert!(has(rt, "fingerprint"));
    tap(rt, "trust");
    until(rt, "home", |s| s.routes.root() == &Screen::Home).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn signs_in_by_the_browser_and_decides_an_approval_once() {
    let held = approval();
    let instance = ScriptedInstance::builder()
        .approval(ApprovalScript::pending(held.clone()))
        .start()
        .await
        .expect("the instance starts");
    let (mut rt, platform) = phone(&instance);
    sign_in(&mut rt, &platform, &instance).await;
    assert!(rt.state.admitted.approvals);
    until(&mut rt, "the held call", |s| s.waiting_approvals() == 1).await;
    rt.update(|s, _| s.go(Destination::Approvals));
    rt.frame(1.0 / 60.0);
    let row = format!("approval-{}", held.call_id);
    tap(&mut rt, &row);
    until(&mut rt, "the card", |s| {
        s.routes.top() == &Screen::Approval(held.call_id.clone())
    })
    .await;
    tap(&mut rt, "allow");
    until(&mut rt, "the recorded decision", |s| {
        s.waiting_approvals() == 0
            && s.approvals
                .queue
                .as_ref()
                .is_some_and(|q| q.recent.len() == 1)
    })
    .await;
    rt.frame(1.0 / 60.0);
    assert!(
        has(&rt, "resolved"),
        "the card reads resolved once recorded"
    );
    assert_eq!(instance.decisions().len(), 1, "the decision is sent once");
    assert!(
        instance.unscripted_requests().is_empty(),
        "{:?}",
        instance.unscripted_requests()
    );
}

// Home's recent row opens the session it names: tapped on the live phone, it
// pushes the session's page and the instance's own events arrive on it.
#[tokio::test(flavor = "multi_thread")]
async fn a_recent_session_on_home_opens_when_tapped() {
    let (context, script) = session();
    let instance = ScriptedInstance::builder()
        .session(script)
        .start()
        .await
        .expect("the instance starts");
    let (mut rt, platform) = phone(&instance);
    sign_in(&mut rt, &platform, &instance).await;
    let row = format!("recent-{context}");
    for _ in 0..1000 {
        rt.frame(1.0 / 60.0);
        if has(&rt, &row) {
            break;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    assert_eq!(rt.state.routes.top(), &Screen::Home);
    tap(&mut rt, &row);
    until(&mut rt, "the session's page", |s| {
        matches!(s.routes.top(), Screen::Run(_) | Screen::Chat)
    })
    .await;
    until(&mut rt, "the session's reply", |s| {
        s.run.events.iter().any(|event| event.text == "Done")
            || s.conversation.open.iter().flat_map(|open| &open.lines).any(|line| {
                matches!(line, systemprompt_ui_sections::conversation::model::Line::Reply { text, .. } if text.contains("Done"))
            })
    })
    .await;
    assert!(
        instance.unscripted_requests().is_empty(),
        "{:?}",
        instance.unscripted_requests()
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn follows_a_run_to_its_end() {
    let (context, script) = session();
    let instance = ScriptedInstance::builder()
        .session(script)
        .start()
        .await
        .expect("the instance starts");
    let (mut rt, platform) = phone(&instance);
    sign_in(&mut rt, &platform, &instance).await;
    until(&mut rt, "the run listed", |s| s.runs.rows.len() == 1).await;
    rt.update(|s, _| s.go(Destination::Runs));
    rt.frame(1.0 / 60.0);
    tap(&mut rt, &format!("run-{context}"));
    until(&mut rt, "the run's message", |s| {
        s.run.events.iter().any(|event| event.text == "Done")
    })
    .await;
    until(&mut rt, "the run finished", |s| s.run.finished).await;
    rt.frame(1.0 / 60.0);
    assert!(has(&rt, "run-finished"));
    assert!(
        instance.unscripted_requests().is_empty(),
        "{:?}",
        instance.unscripted_requests()
    );
}
