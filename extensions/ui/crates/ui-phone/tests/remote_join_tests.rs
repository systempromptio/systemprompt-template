// The remote pages joined to core's RemoteControl over a scripted desktop
// link: a typed code read and paired, the sessions list filled from the
// desktop's events, a session opened into its groups, a prompt, an answer,
// an approval and a stop reaching the desktop, the desktop going away and
// returning, revoked, a changed key, unpair, and a scan closed or refused,
// all through the phone's poll.

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use systemprompt_identifiers::engine::SessionId;
use systemprompt_mobile::{
    DesktopLink, DesktopPairing, LinkEvent, LinkFault, LinkFuture, PairedEvent, PairedReply,
    RemoteAnswer, RemoteControl, RemoteRequest,
};
use systemprompt_ui_phone::components::theme::rune::{Key, KeyEvent, Mods, Runtime};
use systemprompt_ui_phone::live::RemoteJoin;
use systemprompt_ui_phone::model::Camera;
use systemprompt_ui_phone::state::remote::{
    RemoteBlock, RemoteLink, RemotePairFailure, RemotePairStep, RemoteScreen,
};
use systemprompt_ui_phone::view::TOGGLE_KEY;
use systemprompt_ui_phone::{Effect, PhoneState, Screen};
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};

use crate::support::{COMPACT, run, settle, signed_in, words};

const TOOLS: &str = include_str!("fixtures/remote/tools.events.json");
const QUESTION: &str = include_str!("fixtures/remote/question-pending.events.json");
const PERMISSION: &str = include_str!("fixtures/remote/permission.events.json");
const TOOLS_ROOT: &str = "ses_001a1986ebfa007eae492d5343";
const QUESTION_ROOT: &str = "ses_001a1986f0957033d49adec6cc";
const PERMISSION_ROOT: &str = "ses_001a1986eff6b02459a95c30ff";

#[derive(Debug)]
struct Desk {
    sent: Mutex<Vec<RemoteRequest>>,
    paired_as: Mutex<Option<String>>,
    connect_fault: Mutex<Option<LinkFault>>,
    forgotten: Mutex<bool>,
    events: UnboundedSender<LinkEvent>,
    heard: tokio::sync::Mutex<UnboundedReceiver<LinkEvent>>,
}

impl Desk {
    fn new() -> Arc<Self> {
        let (events, heard) = unbounded_channel();
        Arc::new(Self {
            sent: Mutex::new(Vec::new()),
            paired_as: Mutex::new(None),
            connect_fault: Mutex::new(None),
            forgotten: Mutex::new(false),
            events,
            heard: tokio::sync::Mutex::new(heard),
        })
    }

    fn say(&self, event: LinkEvent) {
        self.events.send(event).expect("the phone listens");
    }

    // Why: a recorded scenario's events (the question's cut while its tool
    // runs), less the reply that settles what it asked, so the question and
    // the permission still wait on the phone.
    fn replay(&self, scenario: &str) {
        let recorded: serde_json::Value = serde_json::from_str(scenario).expect("a fixture");
        for event in recorded["events"].as_array().expect("events") {
            let kind = event["type"].as_str().unwrap_or_default();
            if matches!(
                kind,
                "question_settled" | "permission_replied" | "desktop_named"
            ) {
                continue;
            }
            let event: PairedEvent = serde_json::from_value(event.clone()).expect("an event");
            self.say(LinkEvent::Model(Box::new(event)));
        }
    }

    fn sent(&self) -> Vec<RemoteRequest> {
        self.sent.lock().expect("lock").clone()
    }
}

impl DesktopLink for Desk {
    fn pair(&self, pairing: &DesktopPairing, phone_name: &str) -> LinkFuture<'_, ()> {
        *self.paired_as.lock().expect("lock") =
            Some(format!("{} as {phone_name}", pairing.instance()));
        Box::pin(async { Ok(()) })
    }

    fn connect(&self) -> LinkFuture<'_, ()> {
        let fault = *self.connect_fault.lock().expect("lock");
        Box::pin(async move { fault.map_or(Ok(()), Err) })
    }

    fn call(&self, request: RemoteRequest) -> LinkFuture<'_, RemoteAnswer> {
        self.sent.lock().expect("lock").push(request);
        Box::pin(async { Ok(RemoteAnswer::Done) })
    }

    fn next(&self) -> LinkFuture<'_, Option<LinkEvent>> {
        Box::pin(async move { Ok(self.heard.lock().await.recv().await) })
    }

    fn forget(&self) -> LinkFuture<'_, ()> {
        *self.forgotten.lock().expect("lock") = true;
        Box::pin(async { Ok(()) })
    }
}

fn base64url(bytes: &[u8]) -> String {
    const DIGITS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    let mut out = String::new();
    for chunk in bytes.chunks(3) {
        let word = chunk.iter().enumerate().fold(0u32, |word, (at, byte)| {
            word | (u32::from(*byte) << (16 - 8 * at))
        });
        for at in 0..=chunk.len() {
            out.push(char::from(DIGITS[((word >> (18 - 6 * at)) & 63) as usize]));
        }
    }
    out
}

fn code() -> String {
    let expires = chrono::Utc::now().timestamp_millis() + 600_000;
    let payload = serde_json::json!({
        "v": 1,
        "instance": "https://demo.example",
        "desktopKey": base64url(&[7; 32]),
        "token": base64url(&[9; 32]),
        "expires": expires,
    });
    format!(
        "dynwork://pair#{}",
        base64url(payload.to_string().as_bytes())
    )
}

fn tap(rt: &mut Runtime<PhoneState>, key: &str) {
    settle(rt);
    crate::support::tap(rt, key);
    settle(rt);
}

fn session(id: &str) -> SessionId {
    SessionId::parse(id).expect("a session id")
}

fn phone(desk: &Arc<Desk>) -> Runtime<PhoneState> {
    let (state, _) = signed_in(COMPACT);
    let link: Arc<dyn DesktopLink> = Arc::<Desk>::clone(desk);
    let join = RemoteJoin::new(RemoteControl::new(link, false));
    let mut state = state.with_remote(join);
    state.open_remote();
    run(state, COMPACT, false)
}

fn wait(rt: &mut Runtime<PhoneState>, what: &str, done: impl Fn(&PhoneState) -> bool) {
    let until = Instant::now() + Duration::from_secs(10);
    while !done(&rt.state) {
        assert!(
            Instant::now() < until,
            "waited too long for {what}: {:?} {:?} {:?} {:?} {:?} {:?}",
            rt.state.remote.screen,
            rt.state.remote.code.text,
            rt.state.remote.step,
            rt.state.remote.fault,
            rt.state.remote.link,
            rt.state.remote.outbox
        );
        std::thread::sleep(Duration::from_millis(10));
        rt.frame(1.0 / 60.0);
    }
    rt.frame(1.0 / 60.0);
}

fn paired(desk: &Arc<Desk>) -> Runtime<PhoneState> {
    let mut rt = phone(desk);
    tap(&mut rt, "remote-pair-desktop");
    assert_eq!(rt.state.remote.screen, RemoteScreen::Pair);
    rt.state.remote.code.text = code();
    rt.state.remote.read_code();
    wait(&mut rt, "the offer", |s| {
        matches!(s.remote.step, RemotePairStep::Confirm(_))
    });
    "Pixel".clone_into(&mut rt.state.remote.name.text);
    tap(&mut rt, "pair-confirm");
    wait(&mut rt, "the paired desktop", |s| {
        s.remote.screen == RemoteScreen::Sessions && s.remote.link == RemoteLink::Connected
    });
    rt
}

fn listed(desk: &Arc<Desk>) -> Runtime<PhoneState> {
    let mut rt = paired(desk);
    desk.say(LinkEvent::Model(Box::new(PairedEvent::DesktopNamed {
        name: "Studio Mac".to_owned(),
    })));
    for scenario in [TOOLS, QUESTION, PERMISSION] {
        desk.replay(scenario);
    }
    wait(&mut rt, "three sessions", |s| s.remote.sessions.len() == 3);
    rt
}

fn open(rt: &mut Runtime<PhoneState>, id: &str) {
    tap(rt, &format!("session-{id}"));
    wait(rt, "the open session", |s| {
        s.remote
            .session
            .as_ref()
            .is_some_and(|open| open.row.id.as_str() == id)
    });
}

#[test]
fn the_drawer_opens_remote_control() {
    let (state, _) = signed_in(COMPACT);
    let mut rt = run(state, COMPACT, false);
    tap(&mut rt, TOGGLE_KEY);
    for _ in 0..120 {
        rt.frame(1.0 / 60.0);
    }
    tap(&mut rt, "nav-remote");
    assert_eq!(*rt.state.routes.root(), Screen::Remote);
}

#[test]
fn a_typed_code_pairs_and_the_desktop_fills_the_list() {
    let desk = Desk::new();
    let mut rt = listed(&desk);
    assert_eq!(
        desk.paired_as.lock().expect("lock").as_deref(),
        Some("https://demo.example as Pixel")
    );
    assert_eq!(desk.sent().first(), Some(&RemoteRequest::Sync));
    let text = words(&rt);
    assert!(text.contains("Studio Mac"), "{text}");
    assert!(text.contains("question"), "{text}");
    let desktop = rt
        .state
        .remote
        .desktops
        .first()
        .expect("one desktop")
        .clone();
    assert!(desktop.online);
    assert_eq!(desktop.instance, "https://demo.example");
    tap(&mut rt, "remote-back");
    assert!(words(&rt).contains("Renaming it from the phone is not offered yet"));
}

#[test]
fn an_unreadable_code_is_refused_before_pairing() {
    let desk = Desk::new();
    let mut rt = phone(&desk);
    tap(&mut rt, "remote-pair-desktop");
    "0a1b2c".clone_into(&mut rt.state.remote.code.text);
    rt.frame(1.0 / 60.0);
    rt.state.remote.read_code();
    wait(&mut rt, "the refusal", |s| {
        matches!(s.remote.step, RemotePairStep::Failed(_))
    });
    assert!(words(&rt).contains("This is not a pairing code."));
    assert!(desk.paired_as.lock().expect("lock").is_none());
}

#[test]
fn a_session_opens_into_its_tool_groups_and_takes_a_prompt_and_a_stop() {
    let desk = Desk::new();
    let mut rt = listed(&desk);
    open(&mut rt, TOOLS_ROOT);
    let open = rt.state.remote.session.clone().expect("open");
    assert!(
        open.turns
            .iter()
            .flat_map(|t| &t.blocks)
            .any(|b| matches!(b, RemoteBlock::Tools { tools, .. } if !tools.is_empty()))
    );
    "Carry on".clone_into(&mut rt.state.remote.draft.text);
    rt.state.remote.prompt();
    rt.state.remote.stop();
    wait(&mut rt, "the stop", |_| {
        desk.sent().contains(&RemoteRequest::Stop {
            session_id: session(TOOLS_ROOT),
        })
    });
    let sent = desk.sent();
    assert!(sent.contains(&RemoteRequest::Open {
        session_id: session(TOOLS_ROOT)
    }));
    assert!(sent.contains(&RemoteRequest::Prompt {
        session_id: session(TOOLS_ROOT),
        text: "Carry on".to_owned()
    }));
}

#[test]
fn a_pending_question_is_answered_from_the_phone() {
    let desk = Desk::new();
    let mut rt = listed(&desk);
    open(&mut rt, QUESTION_ROOT);
    let question = rt
        .state
        .remote
        .pending_question()
        .cloned()
        .expect("a pending question");
    assert!(words(&rt).contains("Which language should the greeting use?"));
    let label = question.items[0].options[0].label.clone();
    rt.state.remote.choose(0, label.clone());
    rt.state.remote.answer();
    wait(&mut rt, "the answer", |_| {
        desk.sent()
            .iter()
            .any(|r| matches!(r, RemoteRequest::Answer { .. }))
    });
    assert!(desk.sent().contains(&RemoteRequest::Answer {
        question_id: question.id,
        answers: vec![vec![label]],
    }));
}

#[test]
fn a_permission_is_approved_once_by_key() {
    let desk = Desk::new();
    let mut rt = listed(&desk);
    open(&mut rt, PERMISSION_ROOT);
    let permission = rt
        .state
        .remote
        .session
        .as_ref()
        .and_then(|s| s.permissions.first().cloned())
        .expect("a waiting permission");
    rt.state.remote.decide(permission.id.clone(), true);
    wait(&mut rt, "the decision", |_| {
        desk.sent()
            .iter()
            .any(|r| matches!(r, RemoteRequest::Decide { .. }))
    });
    assert!(desk.sent().contains(&RemoteRequest::Decide {
        permission_id: permission.id,
        reply: PairedReply::Once,
    }));
    let escape = KeyEvent {
        key: Key::Escape,
        mods: Mods::default(),
    };
    assert!(rt.state.remote_key(&escape));
    assert_eq!(rt.state.remote.screen, RemoteScreen::Sessions);
}

#[test]
fn the_desktop_goes_away_and_returns_then_revokes() {
    let desk = Desk::new();
    let mut rt = listed(&desk);
    desk.say(LinkEvent::Closed {
        code: 1006,
        reason: "gone".to_owned(),
    });
    wait(&mut rt, "reconnecting", |s| {
        matches!(s.remote.link, RemoteLink::Reconnecting { attempt: 1 })
    });
    assert!(words(&rt).contains("Reconnecting to Studio Mac, attempt 1"));
    wait(&mut rt, "connected again", |s| {
        s.remote.link == RemoteLink::Connected
    });
    desk.say(LinkEvent::Closed {
        code: 4003,
        reason: "revoked".to_owned(),
    });
    wait(&mut rt, "revoked", |s| s.remote.link == RemoteLink::Revoked);
    assert!(words(&rt).contains("Studio Mac unpaired this phone"));
    tap(&mut rt, "action");
    assert_eq!(rt.state.remote.screen, RemoteScreen::Pair);
}

#[test]
fn a_desktop_that_answers_with_another_key_asks_to_pair_again() {
    let desk = Desk::new();
    let mut rt = listed(&desk);
    *desk.connect_fault.lock().expect("lock") = Some(LinkFault::KeyMismatch);
    desk.say(LinkEvent::Closed {
        code: 1006,
        reason: "gone".to_owned(),
    });
    wait(&mut rt, "the changed key", |s| {
        s.remote.link == RemoteLink::KeyChanged
    });
    assert!(words(&rt).contains("answered with another key"));
}

#[test]
fn unpair_forgets_the_desktop() {
    let desk = Desk::new();
    let mut rt = listed(&desk);
    tap(&mut rt, "remote-back");
    let id = rt.state.remote.desktops[0].id.clone();
    tap(&mut rt, &format!("desktop-unpair-{id}"));
    tap(&mut rt, &format!("desktop-unpair-yes-{id}"));
    wait(&mut rt, "no desktop", |s| s.remote.desktops.is_empty());
    assert!(*desk.forgotten.lock().expect("lock"));
    assert!(rt.state.remote.paired.is_none());
}

#[test]
fn a_scan_asks_the_camera_and_its_code_reads_on_the_pair_page() {
    let desk = Desk::new();
    let (state, platform) = signed_in(COMPACT);
    let link: Arc<dyn DesktopLink> = Arc::<Desk>::clone(&desk);
    let mut state = state.with_remote(RemoteJoin::new(RemoteControl::new(link, false)));
    state.open_remote();
    let mut rt = run(state, COMPACT, false);
    tap(&mut rt, "remote-pair-desktop");
    tap(&mut rt, "pair-scan");
    assert!(platform.effects().contains(&Effect::PairingScanRequested));
    rt.state.pairing_scanned(code());
    wait(&mut rt, "the offer", |s| {
        matches!(s.remote.step, RemotePairStep::Confirm(_))
    });
}

#[test]
fn a_restarted_phone_keeps_its_desktop_without_pairing_again() {
    let desk = Desk::new();
    let (state, _) = signed_in(COMPACT);
    let link: Arc<dyn DesktopLink> = Arc::<Desk>::clone(&desk);
    // Why: a control made over a vault that kept the desktop starts paired,
    // as App::remote_control does after a restart.
    let mut state = state.with_remote(RemoteJoin::new(RemoteControl::new(link, true)));
    state.open_remote();
    let mut rt = run(state, COMPACT, false);
    wait(&mut rt, "the kept desktop", |s| {
        s.remote.desktops.len() == 1
    });
    assert!(rt.state.remote.paired.is_some());
    assert!(desk.paired_as.lock().expect("lock").is_none());
}

#[test]
fn a_closed_or_refused_scan_leaves_the_pair_page_its_spinner() {
    let desk = Desk::new();
    let (state, _platform) = signed_in(COMPACT);
    let link: Arc<dyn DesktopLink> = Arc::<Desk>::clone(&desk);
    let mut state = state.with_remote(RemoteJoin::new(RemoteControl::new(link, false)));
    state.open_remote();
    let mut rt = run(state, COMPACT, false);
    tap(&mut rt, "remote-pair-desktop");
    tap(&mut rt, "pair-scan");
    assert_eq!(rt.state.remote.step, RemotePairStep::Reading);
    // Why: through the runtime, as the host's report arrives, so the page
    // redraws from the new step.
    rt.update(|s, _| s.type_pairing_code());
    assert_eq!(rt.state.remote.step, RemotePairStep::Enter);
    tap(&mut rt, "pair-scan");
    rt.update(|s, _| s.pairing_refused());
    assert_eq!(
        rt.state.remote.step,
        RemotePairStep::Failed(RemotePairFailure::CameraDenied)
    );
    assert_eq!(
        rt.state.camera,
        Camera::Off,
        "the sign-in's camera is untouched"
    );
}
