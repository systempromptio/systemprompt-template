//! Cloud chats over the fake instance, the server-sent events decoder, and how
//! a refusal reads.

use chrono::{TimeZone, Utc};
use serde_json::json;
use systemprompt_device_members::routines::chats::{
    ChatEventBody, ChatMessageId, ChatModels, ChatPromptRequest, ChatSseDecoder, ChatThreadId,
    ChatsApi, ChatsError, CloudChatMessage, ThreadPatch, decode_replay,
};

use super::fake_chats::FakeChats;

fn chats() -> FakeChats {
    let models: ChatModels =
        serde_json::from_value(json!({ "models": [], "default": null })).expect("models");
    FakeChats::new(
        Utc.with_ymd_and_hms(2026, 12, 1, 9, 0, 0)
            .single()
            .expect("a time"),
        models,
    )
}

fn thread() -> ChatThreadId {
    ChatThreadId::new("ses_01")
}

fn titled(title: &str) -> ThreadPatch {
    ThreadPatch {
        title: Some(title.to_owned()),
        ..ThreadPatch::default()
    }
}

#[tokio::test]
async fn a_stale_revision_is_refused_with_the_thread_as_it_is() {
    let chats = chats();
    let created = chats
        .create_thread(&thread(), &titled("Plans"))
        .await
        .expect("created");
    assert_eq!(created.revision, 1);
    let renamed = chats
        .update_thread(&thread(), 1, &titled("Q1 plans"))
        .await
        .expect("renamed");
    assert_eq!(renamed.revision, 2);
    let stale = chats.update_thread(&thread(), 1, &titled("Other")).await;
    assert!(
        matches!(stale, Err(ChatsError::Conflict { current: Some(ref now) }) if now.title == "Q1 plans")
    );
}

#[tokio::test]
async fn the_feed_lists_live_threads_then_every_change_with_tombstones() {
    let chats = chats();
    chats
        .create_thread(&thread(), &titled("Plans"))
        .await
        .expect("created");
    let first = chats.changes(None, None).await.expect("a page");
    assert_eq!(first.threads.len(), 1);
    chats.delete_thread(&thread(), 1).await.expect("deleted");
    let next = chats
        .changes(Some(&first.cursor), None)
        .await
        .expect("a page");
    assert!(next.threads[0].deleted);
    assert!(
        chats
            .changes(None, None)
            .await
            .expect("a page")
            .threads
            .is_empty()
    );
}

#[tokio::test]
async fn a_prompt_is_sent_once_and_its_reply_streams() {
    let chats = chats();
    chats
        .create_thread(&thread(), &ThreadPatch::default())
        .await
        .expect("created");
    chats.set_reply("Here is the plan.");
    let prompt = ChatPromptRequest::text(ChatMessageId::new("msg_1"), "Plan Q1");
    let accepted = chats.prompt(&thread(), &prompt).await.expect("accepted");
    let again = chats
        .prompt(&thread(), &prompt)
        .await
        .expect("accepted again");
    assert_eq!(accepted, again);
    let page = chats.messages(&thread(), None, None).await.expect("a page");
    assert_eq!(page.messages.len(), 2);
    assert_eq!(page.messages[0].id, accepted.assistant_message_id);
    let events = chats.replay(&thread(), 0).await.expect("events");
    assert!(events.last().expect("an event").is_terminal());
    assert!(events.iter().any(|event| event.body()
        == ChatEventBody::TextDelta {
            reply: accepted.assistant_message_id.clone(),
            delta: "Here is the plan.".to_owned(),
        }));
    assert_eq!(chats.replay(&thread(), 3).await.expect("events").len(), 1);
}

#[tokio::test]
async fn history_pages_back_from_a_message() {
    let chats = chats();
    chats
        .create_thread(&thread(), &ThreadPatch::default())
        .await
        .expect("created");
    for n in 1..=3 {
        chats
            .prompt(
                &thread(),
                &ChatPromptRequest::text(ChatMessageId::new(format!("msg_{n}")), "hi"),
            )
            .await
            .expect("sent");
    }
    let first = chats
        .messages(&thread(), None, Some(4))
        .await
        .expect("a page");
    assert!(first.more);
    let before = first.before.expect("a cursor");
    let rest = chats
        .messages(&thread(), Some(&before), Some(4))
        .await
        .expect("a page");
    assert_eq!(rest.messages.len(), 2);
    assert!(!rest.more);
}

#[test]
fn the_decoder_joins_split_frames_and_skips_heartbeats() {
    let mut decoder = ChatSseDecoder::new();
    assert!(
        decoder
            .push(b": heartbeat\n\nid: 4\ndata: {\"a\"")
            .is_empty()
    );
    let frames = decoder.push(b":1}\ndata: x\r\n\r\n");
    assert_eq!(frames.len(), 1);
    assert_eq!(frames[0].id.as_deref(), Some("4"));
    assert_eq!(frames[0].data, "{\"a\":1}\nx");
}

#[test]
fn a_replay_keeps_each_sequence_once() {
    let event = |id: &str| {
        format!(
            "id: {id}\ndata: {{\"id\":\"evt\",\"created\":1,\"type\":\"session.text.delta\",\"data\":{{\"assistantMessageID\":\"msg_r\",\"delta\":\"a\"}}}}\n\n"
        )
    };
    let body = format!("{}{}{}", event("1"), event("2"), event("2"));
    let events = decode_replay(body.as_bytes()).expect("events");
    assert_eq!(events.len(), 2);
}

#[test]
fn a_refusal_reads_by_its_key() {
    let conflict = br#"{"error":{"key":"revision_conflict","message":"m"},"current":{"id":"ses_01","title":"t","model":null,"revision":3,"time":{"created":1,"updated":2},"deleted":false,"created_at":"2026-12-01T09:00:00Z","updated_at":"2026-12-01T09:00:00Z","archived_at":null,"deleted_at":null}}"#;
    assert!(
        matches!(ChatsError::from_refusal(409, conflict), ChatsError::Conflict { current: Some(ref now) } if now.revision == 3)
    );
    let denied = br#"{"error":{"key":"model_not_allowed","message":"m"}}"#;
    assert!(matches!(
        ChatsError::from_refusal(403, denied),
        ChatsError::ModelNotAllowed
    ));
    assert!(matches!(
        ChatsError::from_refusal(500, b"oops"),
        ChatsError::Refused { status: 500, .. }
    ));
}

#[test]
fn a_message_keeps_every_field_of_its_document() {
    let raw = json!({ "id": "msg_1", "type": "assistant", "parts": [{ "type": "text", "text": "x" }], "time": { "created": 1 } });
    let message: CloudChatMessage = serde_json::from_value(raw.clone()).expect("a message");
    assert_eq!(serde_json::to_value(&message).expect("encoded"), raw);
}
