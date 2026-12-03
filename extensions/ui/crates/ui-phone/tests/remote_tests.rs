// Remote control on the phone: pairing (scan, typed code, the key to
// confirm, every refusal), the paired desktops (presence, rename, unpair
// with confirm), and one session driven from the phone (groups, the pending
// question, permissions, the composer and stop, a desktop that went away),
// at Compact and Regular, in each language.

use chrono::TimeDelta;
use systemprompt_identifiers::DeviceId;
use systemprompt_identifiers::engine::{PermissionId, QuestionId, SessionId};
use systemprompt_ui_phone::components::locale::Locale;
use systemprompt_ui_phone::components::size_class::SizeClass;
use systemprompt_ui_phone::components::theme::current;
use systemprompt_ui_phone::components::theme::rune::{Cx, El, Env, Runtime, Spring};
use systemprompt_ui_phone::entry::install_theme;
use systemprompt_ui_phone::state::remote::{
    PhoneRemoteHost, PhoneRemoteIntent, PhoneRemoteLoad, PhoneRemoteState, RemoteBlock,
    RemoteDesktopRow, RemoteLink, RemoteOption, RemotePairFailure, RemotePairOffer, RemotePairStep,
    RemotePermission, RemoteQuestion, RemoteQuestionItem, RemoteScreen, RemoteSession,
    RemoteSessionRow, RemoteStatus, RemoteTool, RemoteToolStatus, RemoteTurn, RemoteTurnStatus,
};
use systemprompt_ui_phone::view::remote::{RemoteKeyIntent, remote, remote_bindings};
use systemprompt_ui_phone::view::{Ctx, Insets};

use crate::support::{COMPACT, REGULAR, assert_labelled, assert_touch, has, minutes_ago, now};

// Why: a phone tall enough that a session's foot is on screen to tap.
const TALL: (f32, f32) = (390.0, 2400.0);

struct Host {
    width: f32,
    remote: PhoneRemoteState,
}

impl PhoneRemoteHost for Host {
    fn remote(&mut self) -> &mut PhoneRemoteState {
        &mut self.remote
    }
}

fn draw(h: &Host, _cx: &mut Cx<Host>) -> El {
    let theme = current();
    let c = Ctx {
        t: theme.tokens(false),
        size: SizeClass::from_width(h.width),
        now: h.remote.now,
        reduced: true,
        insets: Insets::default(),
        keyboard: Spring::NONE,
    };
    remote::<Host>(&c, &h.remote)
}

fn mount(remote: PhoneRemoteState, size: (f32, f32)) -> Runtime<Host> {
    install_theme();
    let host = Host {
        width: size.0,
        remote,
    };
    let mut rt = Runtime::new(host, draw, size, Env::new(false, 2.0));
    settle(&mut rt);
    rt
}

fn settle(rt: &mut Runtime<Host>) {
    for _ in 0..120 {
        rt.frame(1.0 / 60.0);
    }
}

fn keys(rt: &Runtime<Host>) -> Vec<String> {
    rt.elements().into_iter().filter_map(|e| e.key).collect()
}

fn tap(rt: &mut Runtime<Host>, key: &str) {
    let (x, y) = rt
        .find(key)
        .unwrap_or_else(|| panic!("no element keyed {key} to tap"));
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    settle(rt);
}

fn words(rt: &Runtime<Host>) -> String {
    rt.elements()
        .into_iter()
        .flat_map(|e| [e.text, e.label])
        .flatten()
        .collect::<Vec<_>>()
        .join(" | ")
}

fn hex(prefix: &str, n: u8) -> String {
    format!("{prefix}_{n:026x}")
}

fn session_id(n: u8) -> SessionId {
    SessionId::parse(&hex("ses", n)).expect("a session id")
}

fn desktop(n: u8, online: bool) -> RemoteDesktopRow {
    RemoteDesktopRow {
        id: DeviceId::try_new(format!("desk-{n}")).expect("a device id"),
        name: format!("Studio {n}"),
        instance: "acme.example".to_owned(),
        online,
        last_seen: Some(minutes_ago(5)),
    }
}

fn base() -> PhoneRemoteState {
    PhoneRemoteState {
        now: now(),
        ..PhoneRemoteState::default()
    }
}

fn listed() -> PhoneRemoteState {
    let mut r = base();
    r.load = PhoneRemoteLoad::Ready;
    r.desktops = vec![desktop(1, true), desktop(2, false)];
    r
}

fn question() -> RemoteQuestion {
    RemoteQuestion {
        id: QuestionId::parse(&hex("qst", 1)).expect("a question id"),
        items: vec![RemoteQuestionItem {
            header: Some("Database".to_owned()),
            question: "Which database?".to_owned(),
            options: vec![
                RemoteOption {
                    label: "Postgres".to_owned(),
                    description: None,
                },
                RemoteOption {
                    label: "SQLite".to_owned(),
                    description: Some("For tests".to_owned()),
                },
            ],
            multiple: false,
        }],
        pending: true,
    }
}

fn permission() -> RemotePermission {
    RemotePermission {
        id: PermissionId::parse(&hex("per", 1)).expect("a permission id"),
        action: "edit".to_owned(),
        resources: vec!["src/lib.rs".to_owned()],
        message: None,
    }
}

fn driving() -> PhoneRemoteState {
    let mut r = listed();
    r.screen = RemoteScreen::Session;
    r.desktop = Some(r.desktops[0].id.clone());
    r.link = RemoteLink::Connected;
    let row = RemoteSessionRow {
        id: session_id(1),
        title: "Fix the build".to_owned(),
        project: "api".to_owned(),
        status: RemoteStatus::NeedsYou,
        updated: minutes_ago(2),
        background: 1,
    };
    r.sessions = vec![row.clone()];
    r.sessions_load = PhoneRemoteLoad::Ready;
    r.session = Some(RemoteSession {
        row,
        turns: vec![RemoteTurn {
            id: "t1".to_owned(),
            user: Some("Make it pass".to_owned()),
            blocks: vec![
                RemoteBlock::Reasoning {
                    text: "Look at the logs".to_owned(),
                    running: false,
                    seconds: Some(4),
                },
                RemoteBlock::Tools {
                    tools: vec![
                        RemoteTool {
                            name: "read".to_owned(),
                            label: "Cargo.toml".to_owned(),
                            status: RemoteToolStatus::Done,
                        },
                        RemoteTool {
                            name: "bash".to_owned(),
                            label: "cargo test".to_owned(),
                            status: RemoteToolStatus::Error,
                        },
                    ],
                    running: 0,
                    failed: 1,
                },
                RemoteBlock::Text {
                    text: "One test fails.".to_owned(),
                    streaming: false,
                },
                RemoteBlock::Question(question()),
            ],
            status: RemoteTurnStatus::Running,
        }],
        questions: vec![question()],
        permissions: vec![permission()],
    });
    r
}

#[test]
fn the_desktops_list_shows_presence_and_last_seen() {
    let rt = mount(listed(), COMPACT);
    let said = words(&rt);
    assert!(said.contains("Studio 1, Connected"), "{said}");
    assert!(said.contains("Last seen 5"), "{said}");
    assert_labelled(&rt);
    assert_touch(&rt);
}

#[test]
fn every_listing_state_is_drawn() {
    for (load, word) in [
        (PhoneRemoteLoad::Loading, "Loading"),
        (PhoneRemoteLoad::Offline, "This phone is offline."),
        (
            PhoneRemoteLoad::Refused,
            "The instance refused remote control.",
        ),
        (
            PhoneRemoteLoad::Failed("timeout".to_owned()),
            "Could not load: timeout",
        ),
    ] {
        let mut r = base();
        r.load = load;
        let rt = mount(r, COMPACT);
        assert!(words(&rt).contains(word), "{word}");
    }
    let mut r = base();
    r.load = PhoneRemoteLoad::Ready;
    assert!(words(&mount(r, REGULAR)).contains("No desktop is paired"));
}

#[test]
fn a_retry_asks_for_the_desktops_again() {
    let mut r = base();
    r.load = PhoneRemoteLoad::Offline;
    let mut rt = mount(r, COMPACT);
    assert!(keys(&rt).iter().any(|k| k == "desktops-notice"));
    tap(&mut rt, "action");
    assert_eq!(rt.state.remote.outbox, vec![PhoneRemoteIntent::Desktops]);
}

#[test]
fn rename_saves_the_new_name() {
    let mut rt = mount(listed(), COMPACT);
    tap(&mut rt, "desktop-rename-desk-1");
    assert!(has(&rt, "desktop-name-desk-1"));
    "Office".clone_into(&mut rt.state.remote.rename.text);
    rt.frame(0.0);
    tap(&mut rt, "desktop-rename-save-desk-1");
    assert_eq!(
        rt.state.remote.outbox,
        vec![PhoneRemoteIntent::Rename {
            desktop: DeviceId::try_new("desk-1").expect("an id"),
            name: "Office".to_owned()
        }]
    );
}

#[test]
fn unpair_asks_first_and_keep_sends_nothing() {
    let mut rt = mount(listed(), COMPACT);
    tap(&mut rt, "desktop-unpair-desk-2");
    assert!(words(&rt).contains("Unpair Studio 2?"));
    tap(&mut rt, "desktop-keep-desk-2");
    assert_eq!(rt.state.remote.outbox, Vec::<PhoneRemoteIntent>::new());
    tap(&mut rt, "desktop-unpair-desk-2");
    tap(&mut rt, "desktop-unpair-yes-desk-2");
    assert_eq!(
        rt.state.remote.outbox,
        vec![PhoneRemoteIntent::Unpair(
            DeviceId::try_new("desk-2").expect("an id")
        )]
    );
}

#[test]
fn pairing_scans_through_the_camera_seam_or_reads_a_typed_code() {
    let mut rt = mount(listed(), COMPACT);
    tap(&mut rt, "remote-pair-desktop");
    assert_eq!(rt.state.remote.screen, RemoteScreen::Pair);
    tap(&mut rt, "pair-scan");
    assert_eq!(rt.state.remote.outbox, vec![PhoneRemoteIntent::Scan]);
    let mut r = base();
    r.screen = RemoteScreen::Pair;
    "dynwork://pair#k1q2".clone_into(&mut r.code.text);
    let mut typed = mount(r, COMPACT);
    tap(&mut typed, "pair-read");
    assert_eq!(
        typed.state.remote.outbox.last(),
        Some(&PhoneRemoteIntent::ReadCode(
            "dynwork://pair#k1q2".to_owned()
        ))
    );
}

#[test]
fn the_fingerprint_is_confirmed_before_pairing() {
    let mut r = base();
    r.screen = RemoteScreen::Pair;
    r.step = RemotePairStep::Confirm(RemotePairOffer {
        instance: "acme.example".to_owned(),
        fingerprint: "a1b2 c3d4 e5f6".to_owned(),
        expires: now() + TimeDelta::minutes(10),
    });
    let mut rt = mount(r, COMPACT);
    let said = words(&rt);
    assert!(said.contains("Desktop key: a1b2 c3d4 e5f6"), "{said}");
    assert!(said.contains("Instance: acme.example"), "{said}");
    assert_labelled(&rt);
    tap(&mut rt, "pair-confirm");
    assert_eq!(
        rt.state.remote.outbox,
        vec![PhoneRemoteIntent::ConfirmPair {
            name: String::new()
        }]
    );
    assert_eq!(rt.state.remote.step, RemotePairStep::Pairing);
}

#[test]
fn every_refusal_says_why_and_offers_a_retry() {
    for (failure, word) in [
        (RemotePairFailure::Expired, "expired"),
        (RemotePairFailure::AlreadyUsed, "already used"),
        (
            RemotePairFailure::WrongInstance {
                expected: "acme".to_owned(),
                found: "other".to_owned(),
            },
            "This code is for other, but this phone is signed in to acme.",
        ),
        (
            RemotePairFailure::RelayUnreachable,
            "Cannot reach the relay",
        ),
        (RemotePairFailure::Unreadable, "not a pairing code"),
        (RemotePairFailure::CameraDenied, "camera is not allowed"),
    ] {
        let mut r = base();
        r.screen = RemoteScreen::Pair;
        r.step = RemotePairStep::Failed(failure);
        let rt = mount(r, COMPACT);
        assert!(words(&rt).contains(word), "{word}");
    }
}

#[test]
fn a_session_shows_its_groups_folded_and_opens_them() {
    let mut rt = mount(driving(), COMPACT);
    let said = words(&rt);
    assert!(said.contains("You: Make it pass"), "{said}");
    assert!(said.contains("Thought for 4 s"), "{said}");
    assert!(said.contains("2 tool calls, 1 failed"), "{said}");
    assert!(!said.contains("bash: cargo test, failed"), "{said}");
    tap(&mut rt, "turn-t1-block-1-toggle");
    assert!(words(&rt).contains("bash: cargo test, failed"));
    assert_labelled(&rt);
}

#[test]
fn the_pending_question_answers_with_the_pick_and_the_reply() {
    let mut r = driving();
    "and in CI".clone_into(&mut r.reply.text);
    let mut rt = mount(r, TALL);
    tap(&mut rt, "question-option-0-1");
    assert!(rt.state.remote.is_chosen(0, "SQLite"));
    tap(&mut rt, "question-answer");
    assert_eq!(
        rt.state.remote.outbox,
        vec![PhoneRemoteIntent::Answer {
            question: question().id,
            answers: vec![vec!["SQLite".to_owned(), "and in CI".to_owned()]],
        }]
    );
}

#[test]
fn a_permission_is_approved_or_denied() {
    let mut rt = mount(driving(), TALL);
    tap(&mut rt, &format!("permission-deny-{}", permission().id));
    tap(&mut rt, &format!("permission-approve-{}", permission().id));
    assert_eq!(
        rt.state.remote.outbox,
        vec![
            PhoneRemoteIntent::Decide {
                permission: permission().id,
                allow: false
            },
            PhoneRemoteIntent::Decide {
                permission: permission().id,
                allow: true
            },
        ]
    );
}

#[test]
fn the_composer_sends_and_a_key_stops() {
    let mut r = driving();
    "Try again".clone_into(&mut r.draft.text);
    r.prompt();
    r.apply(RemoteKeyIntent::Stop);
    assert_eq!(
        r.outbox,
        vec![
            PhoneRemoteIntent::Prompt {
                session: session_id(1),
                text: "Try again".to_owned()
            },
            PhoneRemoteIntent::Stop(session_id(1)),
        ]
    );
    assert_eq!(r.draft.text, "");
}

#[test]
fn nothing_is_sent_while_the_desktop_is_away() {
    let mut r = driving();
    r.link = RemoteLink::Gone;
    "Hello".clone_into(&mut r.draft.text);
    r.prompt();
    assert_eq!(r.outbox, Vec::<PhoneRemoteIntent>::new());
    let rt = mount(r, COMPACT);
    assert!(words(&rt).contains("Studio 1 went away"));
}

#[test]
fn reconnecting_and_offline_are_said() {
    for (link, word) in [
        (
            RemoteLink::Reconnecting { attempt: 2 },
            "Reconnecting to Studio 1, attempt 2",
        ),
        (RemoteLink::Offline, "Studio 1 is not connected"),
        (RemoteLink::Connecting, "Connecting to Studio 1"),
    ] {
        let mut r = driving();
        r.screen = RemoteScreen::Sessions;
        r.link = link;
        let rt = mount(r, REGULAR);
        assert!(words(&rt).contains(word), "{word}");
    }
}

#[test]
fn the_sessions_list_opens_a_session() {
    let mut r = driving();
    r.screen = RemoteScreen::Sessions;
    let mut rt = mount(r, COMPACT);
    assert!(words(&rt).contains("Needs you"));
    tap(&mut rt, &format!("session-{}", session_id(1)));
    assert_eq!(rt.state.remote.screen, RemoteScreen::Session);
    assert_eq!(
        rt.state.remote.outbox,
        vec![PhoneRemoteIntent::Open(session_id(1))]
    );
}

#[test]
fn every_language_draws_the_pages() {
    for locale in [Locale::Es, Locale::Fr, Locale::Nl] {
        let mut r = driving();
        r.locale = locale;
        let rt = mount(r, COMPACT);
        assert!(!words(&rt).contains("Thought for"), "{locale:?}");
    }
}

#[test]
fn every_key_intent_has_a_binding() {
    let bound = remote_bindings(Locale::En)
        .iter()
        .filter_map(|b| b.intent(None))
        .collect::<Vec<_>>();
    for intent in [
        RemoteKeyIntent::Back,
        RemoteKeyIntent::PairDesktop,
        RemoteKeyIntent::Scan,
        RemoteKeyIntent::Retry,
        RemoteKeyIntent::Send,
        RemoteKeyIntent::Stop,
        RemoteKeyIntent::Answer,
        RemoteKeyIntent::Approve,
        RemoteKeyIntent::Deny,
    ] {
        assert!(bound.contains(&intent), "{intent:?}");
    }
}
