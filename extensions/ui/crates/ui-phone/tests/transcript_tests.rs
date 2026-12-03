// The chat transcript from a conversation snapshot: my lines survive the
// session stream's opening snapshot, which carries them as the session's own
// user messages, a prompt the stream also replays live is drawn once, a
// session that stopped says why, a chat is listed once although it is also
// a run, and a draft clears only when its own conversation takes the send.

use std::time::SystemTime;

use systemprompt_identifiers::{AgentName, MessageId};
use systemprompt_mobile::{
    ChatMessage, ComposerSnapshot, ConversationSnapshot, FeaturePhase, SentMessage, SessionEvent,
    StreamPhase, TranscriptItem,
};
use systemprompt_models::agui::{AgUiEvent, AgUiEventType, MessageRole, RunErrorPayload};
use systemprompt_ui_phone::bind::{apply, conversation};
use systemprompt_ui_phone::live::Update;
use systemprompt_ui_phone::model::{ChatLine, SessionRow, Tone};

use crate::support::{COMPACT, context, has, now, run, run_row, signed_in};

const PROMPT: &str = "What is 17 plus 25?";

fn message(role: MessageRole, text: &str) -> ChatMessage {
    ChatMessage {
        message_id: MessageId::generate(),
        role,
        text: text.to_owned(),
        complete: true,
    }
}

fn snapshot(transcript: Vec<TranscriptItem>, messages: Vec<ChatMessage>) -> ConversationSnapshot {
    ConversationSnapshot {
        phase: FeaturePhase::Content,
        agent: AgentName::try_new("builder").expect("an agent name"),
        context_id: None,
        events: Vec::new(),
        messages,
        tools: Vec::new(),
        transcript,
        held: Vec::new(),
        stream: StreamPhase::Live,
        composer: ComposerSnapshot {
            text: String::new(),
            dictated: false,
            attachments: Vec::new(),
        },
        sent: vec![SentMessage {
            text: PROMPT.to_owned(),
            attachments: Vec::new(),
            at: now(),
        }],
        sending: false,
        send_fault: None,
        stopping: false,
        stopped: false,
        control_fault: None,
    }
}

fn reply() -> Vec<ChatLine> {
    vec![
        ChatLine::Me {
            text: PROMPT.to_owned(),
            at: Some(now()),
        },
        ChatLine::Agent {
            text: "42".to_owned(),
            complete: true,
        },
    ]
}

#[test]
fn my_line_survives_the_opening_snapshot() {
    let model = conversation(
        &snapshot(
            vec![
                TranscriptItem::Message { index: 0 },
                TranscriptItem::Message { index: 1 },
            ],
            vec![
                message(MessageRole::User, PROMPT),
                message(MessageRole::Assistant, "42"),
            ],
        ),
        &[],
    );
    assert_eq!(model.lines, reply());
}

#[test]
fn a_prompt_replayed_live_beside_my_sent_line_is_drawn_once() {
    let model = conversation(
        &snapshot(
            vec![
                TranscriptItem::Sent { index: 0 },
                TranscriptItem::Message { index: 0 },
                TranscriptItem::Message { index: 1 },
            ],
            vec![
                message(MessageRole::User, PROMPT),
                message(MessageRole::Assistant, "42"),
            ],
        ),
        &[],
    );
    assert_eq!(model.lines, reply());
}

#[test]
fn a_user_line_this_device_did_not_send_has_no_time() {
    let model = conversation(
        &snapshot(
            vec![TranscriptItem::Message { index: 0 }],
            vec![message(MessageRole::User, "Sent from the desktop")],
        ),
        &[],
    );
    assert_eq!(
        model.lines,
        vec![ChatLine::Me {
            text: "Sent from the desktop".to_owned(),
            at: None,
        }]
    );
}

fn mine_only() -> ConversationSnapshot {
    snapshot(
        vec![TranscriptItem::Message { index: 0 }],
        vec![message(MessageRole::User, PROMPT)],
    )
}

#[test]
fn a_run_error_says_why_the_session_stopped() {
    let mut stopped = mine_only();
    let error = AgUiEvent::RunError {
        timestamp: now(),
        payload: RunErrorPayload {
            message: "the role exited".to_owned(),
            code: Some("role_failed".to_owned()),
        },
    };
    stopped.events = vec![SessionEvent {
        seq: 4,
        turn: 1,
        kind: AgUiEventType::RunError,
        at: SystemTime::now(),
        body: serde_json::to_string(&error).expect("an event body"),
    }];
    let model = conversation(&stopped, &[]);
    assert_eq!(
        model.ended.as_deref(),
        Some("The agent stopped before it finished.")
    );
}

#[test]
fn a_stream_that_ends_on_my_line_was_never_answered() {
    let mut unanswered = mine_only();
    assert_eq!(conversation(&unanswered, &[]).ended, None, "still live");
    unanswered.stream = StreamPhase::Finished;
    assert_eq!(
        conversation(&unanswered, &[]).ended.as_deref(),
        Some("The session ended without a reply.")
    );
}

#[test]
fn a_stopped_session_shows_its_callout_with_a_new_chat() {
    let (mut state, _) = signed_in(COMPACT);
    state.routes.reset(systemprompt_ui_phone::Screen::Chat);
    let mut unanswered = mine_only();
    unanswered.stream = StreamPhase::Finished;
    state.chat = conversation(&unanswered, &[]);
    let rt = run(state, COMPACT, false);
    assert!(has(&rt, "chat-ended"));
}

#[test]
fn a_chat_that_is_also_a_run_is_listed_once() {
    let (mut state, _) = signed_in(COMPACT);
    state.runs.rows = vec![run_row(3, 2)];
    state.sessions = vec![SessionRow {
        id: context(3),
        title: "Fix the build".to_owned(),
        mode: "Chat".to_owned(),
        tone: Tone::Good,
        run: false,
        updated_at: now(),
        agent: "builder".to_owned(),
    }];
    let rt = run(state, COMPACT, false);
    let rows = rt
        .elements()
        .iter()
        .filter(|e| {
            e.key.as_deref() == Some(format!("recent-{}", context(3)).as_str()) && !e.exiting
        })
        .count();
    assert_eq!(rows, 1);
}

#[test]
fn a_draft_clears_when_its_conversation_takes_the_send_and_not_otherwise() {
    let (mut state, _) = signed_in(COMPACT);
    state.composer.text = "half a thought".to_owned();
    let mut other = snapshot(Vec::new(), Vec::new());
    other.context_id = Some(context(2));
    apply(&mut state, Update::Conversation(other));
    assert_eq!(
        state.composer.text, "half a thought",
        "another conversation opened"
    );
    let mut before = snapshot(Vec::new(), Vec::new());
    before.context_id = Some(context(2));
    before.sent.clear();
    let mut after = snapshot(Vec::new(), Vec::new());
    after.context_id = Some(context(2));
    apply(&mut state, Update::Conversation(before));
    apply(&mut state, Update::Conversation(after));
    assert!(state.composer.text.is_empty(), "the send was taken");
}
