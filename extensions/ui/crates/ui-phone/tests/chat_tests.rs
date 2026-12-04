// Home and chat: the greeting and suggestions, the first send starting a
// conversation, the transcript in order with held calls inline, Stop while a
// reply streams, a failed send keeping the draft.

use systemprompt_identifiers::CallId;
use systemprompt_ui_phone::components::composer::AGENT_KEY;
use systemprompt_ui_phone::components::theme::rune::TextEdit;
use systemprompt_ui_phone::model::Suggestion;
use systemprompt_ui_phone::{
    Destination, DictationReport, DictationStop, HapticKind, Intent, Screen,
};
use systemprompt_ui_sections::conversation::ConversationProblem;
use systemprompt_ui_sections::conversation::model::{SessionRow, SessionStanding};
use systemprompt_ui_sections::conversation::transcript::Turn;

use crate::support::{
    COMPACT, approval, context, find, has, mine, open, open_chat, reply, run, session_row, settle,
    signed_in, tap, tools, with_agents, with_sessions, words,
};

fn conversation() -> systemprompt_ui_phone::PhoneState {
    let (mut state, _) = signed_in(COMPACT);
    state.routes.reset(Screen::Chat);
    open_chat(
        &mut state,
        vec![
            mine("Fix the build", 1),
            tools(&["edit"]),
            reply("Fixed.", true),
        ],
    );
    state
}

#[test]
fn home_greets_and_offers_each_admitted_destination_with_its_count() {
    let (mut state, _) = signed_in(COMPACT);
    with_agents(&mut state, &["builder"]);
    state.home.suggestions = vec![Suggestion {
        destination: Destination::Approvals,
        label: "Approvals".to_owned(),
        count: 2,
    }];
    let mut rt = run(state, COMPACT, false);
    assert_eq!(find(&rt, "greeting").label.as_deref(), Some("Hello, Ada"));
    assert!(has(&rt, "composer"));
    tap(&mut rt, "suggest-nav-approvals");
    settle(&mut rt);
    assert_eq!(rt.state.routes.top(), &Screen::Approvals);
}

#[test]
fn the_first_send_from_home_starts_a_conversation_then_sends() {
    let (mut state, _) = signed_in(COMPACT);
    with_agents(&mut state, &["builder"]);
    state.conversation.draft = TextEdit::new("Fix the build");
    let mut rt = run(state, COMPACT, false);
    tap(&mut rt, "send");
    assert_eq!(
        rt.state.sent,
        vec![
            Intent::StartChat("builder".to_owned()),
            Intent::ChatSend("Fix the build".to_owned())
        ]
    );
    assert_eq!(rt.state.routes.top(), &Screen::Chat);
}

#[test]
fn a_new_chat_lists_the_agents_to_start_with() {
    let (mut state, _) = signed_in(COMPACT);
    with_agents(&mut state, &["builder", "writer"]);
    state.routes.reset(Screen::Chat);
    let mut rt = run(state, COMPACT, false);
    tap(&mut rt, "agent-writer");
    assert!(
        rt.state
            .sent
            .contains(&Intent::StartChat("writer".to_owned()))
    );
}

#[test]
fn the_transcript_is_in_order_with_absolute_time_in_my_lines() {
    let rt = run(conversation(), COMPACT, false);
    let rows: Vec<f32> = (0..3)
        .map(|i| find(&rt, &format!("line-{i}")).rect[1])
        .collect();
    assert!(rows.windows(2).all(|pair| pair[0] < pair[1]), "{rows:?}");
    let mine = find(&rt, "line-0").label.unwrap_or_default();
    assert!(mine.contains("30 Nov 2026, 08:59 UTC"), "{mine}");
    assert!(words(&rt).contains("Used edit"));
}

#[test]
fn a_held_call_is_decided_inline_without_leaving_the_chat() {
    let (mut state, platform) = signed_in(COMPACT);
    state.routes.reset(Screen::Chat);
    open_chat(&mut state, vec![mine("Deploy it", 1)]);
    open(&mut state).held = vec![approval("c9", 1)];
    let mut rt = run(state, COMPACT, false);
    tap(&mut rt, "held-allow-c9");
    assert!(rt.state.sent.contains(&Intent::Decide {
        id: CallId::new("c9"),
        verdict: systemprompt_ui_sections::approvals::Verdict::Once,
        reason: None,
    }));
    assert_eq!(rt.state.routes.top(), &Screen::Chat, "no navigation");
    assert_eq!(platform.haptics(), vec![HapticKind::Commit]);
}

#[test]
fn the_agent_chip_opens_the_picker_sheet_from_home_and_is_absent_in_a_conversation() {
    let (mut state, _) = signed_in(COMPACT);
    with_agents(&mut state, &["builder", "writer"]);
    let mut rt = run(state, COMPACT, false);
    tap(&mut rt, AGENT_KEY);
    settle(&mut rt);
    assert_eq!(rt.state.routes.top(), &Screen::Home, "a sheet, not a page");
    assert!(has(&rt, "pick-writer"));
    assert!(words(&rt).contains("What writer is for."));
    tap(&mut rt, "pick-writer");
    settle(&mut rt);
    assert_eq!(rt.state.conversation.agent.as_deref(), Some("writer"));
    assert!(!has(&rt, "pick-writer"), "the sheet closes on a pick");
    let rt = run(conversation(), COMPACT, false);
    assert!(has(&rt, "composer") && !has(&rt, AGENT_KEY));
}

#[test]
fn stop_replaces_send_while_a_reply_streams() {
    let mut state = conversation();
    open(&mut state).turn = Turn::Streaming;
    let mut rt = run(state, COMPACT, false);
    assert!(has(&rt, "stop") && !has(&rt, "send"));
    tap(&mut rt, "stop");
    assert!(rt.state.sent.contains(&Intent::ChatStop));
}

#[test]
fn a_failed_send_keeps_the_draft_and_says_why() {
    let mut state = conversation();
    state.conversation.draft = TextEdit::new("Try again please");
    open(&mut state).send_failed = Some(ConversationProblem::Said(
        "The instance could not be reached.".to_owned(),
    ));
    let rt = run(state, COMPACT, false);
    assert_eq!(find(&rt, "chat-fault").role, "alert");
    assert_eq!(rt.state.conversation.draft.text, "Try again please");
}

#[test]
fn the_composer_rides_above_the_keyboard() {
    let mut rt = run(conversation(), COMPACT, false);
    rt.set_keyboard_inset(300.0);
    settle(&mut rt);
    let keyboard_top = COMPACT.1 - 300.0;
    for key in ["composer", "dictate"] {
        let ([_, y, _, h], _) = rt.presented(key).expect("presented");
        assert!(
            y + h <= keyboard_top + 0.5,
            "{key} ends at {} under {keyboard_top}",
            y + h
        );
    }
}

#[test]
fn past_conversations_filter_by_agent_and_page() {
    let (mut state, _) = signed_in(COMPACT);
    state.routes.reset(Screen::Chat);
    with_agents(&mut state, &["builder", "writer"]);
    with_sessions(&mut state, vec![past(11, "Fix the build", "builder")]);
    state.conversation.sessions.more = true;
    let mut rt = run(state, COMPACT, false);
    assert!(has(&rt, &format!("past-{}", context(11))));
    tap(&mut rt, "history-writer");
    tap(&mut rt, "history-all");
    tap(&mut rt, "more-history");
    assert_eq!(
        rt.state.sent,
        vec![
            Intent::FilterHistory(Some("writer".to_owned())),
            Intent::MoreHistory
        ]
    );
    rt.update(|s, _| s.history_agent = Some("writer".to_owned()));
    rt.frame(1.0 / 60.0);
    tap(&mut rt, "history-all");
    assert_eq!(rt.state.sent.last(), Some(&Intent::FilterHistory(None)));
}

fn past(n: u8, title: &str, agent: &str) -> SessionRow {
    SessionRow {
        standing: SessionStanding::Idle,
        ..session_row(n, title, agent, 10)
    }
}

#[test]
fn a_past_conversation_names_its_agent_once() {
    let named = past(21, "Fix the build", "builder").heading();
    assert_eq!(
        (named.title.as_str(), named.agent.as_deref()),
        ("Fix the build", Some("Builder"))
    );
    for unnamed in [past(22, "", "writer"), past(23, "writer", "writer")] {
        let shown = unnamed.heading();
        assert_eq!((shown.title.as_str(), shown.agent), ("Writer", None));
    }
    let (mut state, _) = signed_in(COMPACT);
    state.routes.reset(Screen::Chat);
    with_agents(&mut state, &["builder", "writer"]);
    with_sessions(
        &mut state,
        vec![
            past(11, "Fix the build", "builder"),
            past(12, "Fix the build", "writer"),
            past(13, "", "writer"),
        ],
    );
    let rt = run(state, COMPACT, false);
    let label = |key: &str| find(&rt, key).label.unwrap_or_default();
    assert!(label(&format!("past-{}", context(11))).starts_with("Fix the build, Builder, "));
    assert!(label(&format!("past-{}", context(12))).starts_with("Fix the build, Writer, "));
    let unnamed = label(&format!("past-{}", context(13)));
    assert!(unnamed.starts_with("Writer, ") && !unnamed.starts_with("Writer, Writer"));
    assert!(unnamed.contains("updated"), "{unnamed}");
}

#[test]
fn dictated_words_join_the_draft_and_a_refusal_says_why() {
    let (mut state, _) = signed_in(COMPACT);
    state.conversation.draft = TextEdit::new("Fix");
    state.dictation(DictationReport::Listening {
        heard: "the".to_owned(),
    });
    state.dictation(DictationReport::Heard {
        words: "the build".to_owned(),
    });
    assert_eq!(state.conversation.draft.text, "Fix the build");
    state.dictation(DictationReport::Stopped {
        reason: DictationStop::NoPermission,
    });
    assert!(
        state
            .notice
            .as_deref()
            .is_some_and(|why| why.contains("microphone"))
    );
}
