//! The fold of a run's served events into the transcript's messages: text
//! streamed in parts, a tool call with its arguments and result, a failure
//! as the reply's error, and keys that stay the same from one fold to the
//! next.

use std::time::{Duration, SystemTime};

use systemprompt_mobile::{AgUiEventType, SessionEvent};
use systemprompt_screens::store::{PartBody, ToolState};

use super::transcript_fold::{run, session_id};

const CONTEXT: &str = "1b4e28ba-2fa1-41d2-883f-0016d3cca427";

fn event(seq: u64, kind: AgUiEventType, body: &str) -> SessionEvent {
    SessionEvent {
        seq,
        turn: 0,
        kind,
        at: SystemTime::UNIX_EPOCH + Duration::from_secs(1_800_000_000 + seq),
        body: body.to_owned(),
    }
}

fn reply() -> Vec<SessionEvent> {
    vec![
        event(
            1,
            AgUiEventType::TextMessageStart,
            r#"{"type":"TEXT_MESSAGE_START","timestamp":"2027-01-15T08:00:01Z","messageId":"m1","role":"assistant"}"#,
        ),
        event(
            2,
            AgUiEventType::TextMessageContent,
            r#"{"type":"TEXT_MESSAGE_CONTENT","timestamp":"2027-01-15T08:00:02Z","messageId":"m1","delta":"Hi "}"#,
        ),
        event(
            3,
            AgUiEventType::TextMessageContent,
            r#"{"type":"TEXT_MESSAGE_CONTENT","timestamp":"2027-01-15T08:00:03Z","messageId":"m1","delta":"there"}"#,
        ),
        event(
            4,
            AgUiEventType::ToolCallStart,
            r#"{"type":"TOOL_CALL_START","timestamp":"2027-01-15T08:00:04Z","toolCallId":"t1","toolCallName":"read","parentMessageId":"m1"}"#,
        ),
        event(
            5,
            AgUiEventType::ToolCallArgs,
            r#"{"type":"TOOL_CALL_ARGS","timestamp":"2027-01-15T08:00:05Z","toolCallId":"t1","delta":"{\"path\":\"a\"}"}"#,
        ),
        event(
            6,
            AgUiEventType::ToolCallResult,
            r#"{"type":"TOOL_CALL_RESULT","timestamp":"2027-01-15T08:00:06Z","messageId":"m2","toolCallId":"t1","content":"hello","role":"tool"}"#,
        ),
    ]
}

#[test]
fn a_run_folds_into_its_reply_with_the_tool_and_its_result() {
    let messages = run(CONTEXT, "writer", &reply());
    assert_eq!(messages.len(), 1);
    let parts = &messages[0].parts;
    assert!(matches!(&parts[0].body, PartBody::Text { text, .. } if text == "Hi there"));
    let PartBody::Tool { tool, state, .. } = &parts[1].body else {
        panic!("the second part is the tool call");
    };
    assert_eq!(tool, "read");
    assert!(matches!(state.as_ref(), ToolState::Completed { output, .. } if output == "hello"));
}

#[test]
fn a_failed_run_is_the_error_of_its_reply() {
    let mut events = reply();
    events.push(event(
        7,
        AgUiEventType::RunError,
        r#"{"type":"RUN_ERROR","timestamp":"2027-01-15T08:00:07Z","message":"out of budget"}"#,
    ));
    let messages = run(CONTEXT, "writer", &events);
    let error = messages
        .last()
        .and_then(|m| m.message.as_assistant())
        .and_then(|reply| reply.error.as_ref());
    assert_eq!(error.map(|e| e.message.as_str()), Some("out of budget"));
}

#[test]
fn a_row_keeps_its_key_from_one_fold_to_the_next() {
    let first = run(CONTEXT, "writer", &reply());
    let again = run(CONTEXT, "writer", &reply());
    assert_eq!(first, again);
    assert!(session_id(CONTEXT).is_some());
    assert_eq!(session_id(CONTEXT), session_id(CONTEXT));
    assert_ne!(session_id(CONTEXT), session_id("another"));
}
