//! Which messages take a row of the transcript: prompts with their attachments,
//! replies with reasoning, compaction marks and summaries, and what marks a
//! row as changed.

use systemprompt_engine::store::{
    AssistantMessage, FinishReason, MessageError, MessageErrorKind, PartBody, SessionId,
};
use systemprompt_harness_views::transcript::rows::{RowKey, plain_text, row_keys};

use super::fixtures::{assistant, entry, part, reasoning, state, text, tool, user};
use crate::TestResult;

fn shown(keys: &[RowKey]) -> Vec<usize> {
    keys.iter().map(|key| key.index).collect()
}

#[test]
fn blank_reasoning_and_engine_written_prompts_make_no_rows() -> TestResult {
    let id = SessionId::mint(&crate::IDS);
    let prompt = user(&id);
    let musing = assistant(&id, &prompt.id);
    let reply = assistant(&id, &prompt.id);
    let mut hidden = user(&id);
    hidden.system = true;
    let pending = state(serde_json::json!({ "status": "pending", "input": "" }))?;
    let messages = vec![
        entry(prompt.clone(), vec![text(&id, &prompt.id, "hi")]),
        entry(musing.clone(), vec![reasoning(&id, &musing.id, "  ")]),
        entry(
            reply.clone(),
            vec![
                reasoning(&id, &reply.id, "  "),
                reasoning(&id, &reply.id, "think"),
                text(&id, &reply.id, "a"),
                tool(&id, &reply.id, "read", pending)?,
            ],
        ),
        entry(hidden.clone(), vec![text(&id, &hidden.id, "continue")]),
    ];
    assert_eq!(shown(&row_keys(&messages, false)), [0, 2]);
    Ok(())
}

#[test]
fn finishing_failing_or_completing_a_reply_marks_its_row_changed() {
    let id = SessionId::mint(&crate::IDS);
    let prompt = user(&id);
    let reply = assistant(&id, &prompt.id);
    let answer = text(&id, &reply.id, "a");
    let keyed = |reply: AssistantMessage| row_keys(&[entry(reply, vec![answer.clone()])], false);
    let base = keyed(reply.clone());
    assert_eq!(shown(&base), [0]);

    let mut finished = reply.clone();
    finished.finish = Some(FinishReason::Stop);
    let mut errored = reply.clone();
    errored.error = Some(MessageError {
        kind: MessageErrorKind::Api,
        message: "boom".to_owned(),
        status: None,
        retryable: false,
    });
    let mut completed = reply.clone();
    completed.completed_at = Some(reply.created_at + 5);
    for changed in [finished, errored, completed] {
        let keys = keyed(changed);
        assert_eq!(shown(&keys), [0]);
        assert_ne!(keys, base);
    }

    let blank = text(&id, &reply.id, "  ");
    assert!(row_keys(&[entry(reply, vec![blank])], false).is_empty());
}

#[test]
fn a_prompt_with_an_attachment_and_a_reply_with_reasoning_make_two_rows_in_order() {
    let id = SessionId::mint(&crate::IDS);
    let prompt = user(&id);
    let reply = assistant(&id, &prompt.id);
    let attached = part(
        &id,
        &prompt.id,
        PartBody::File {
            mime: "text/plain".to_owned(),
            name: Some("parser.rs".to_owned()),
            url: "file:///work/parser.rs".to_owned(),
        },
    );
    let messages = vec![
        entry(
            prompt.clone(),
            vec![text(&id, &prompt.id, "Why does the parser fail?"), attached],
        ),
        entry(
            reply.clone(),
            vec![
                reasoning(&id, &reply.id, "The loop stops early."),
                text(&id, &reply.id, "It drops the last token."),
            ],
        ),
    ];
    assert_eq!(shown(&row_keys(&messages, false)), [0, 1]);
    assert_eq!(plain_text(&messages[0]), "Why does the parser fail?");
    assert_eq!(plain_text(&messages[1]), "It drops the last token.");
}

#[test]
fn a_compaction_mark_and_its_summary_each_take_a_row() {
    let id = SessionId::mint(&crate::IDS);
    let prompt = user(&id);
    let mut request = user(&id);
    request.system = true;
    let mut summary = assistant(&id, &request.id);
    summary.system = true;
    let mut unmarked = user(&id);
    unmarked.system = true;
    let mark = part(&id, &request.id, PartBody::Compaction { auto: false });
    let messages = vec![
        entry(
            prompt.clone(),
            vec![text(&id, &prompt.id, "First question")],
        ),
        entry(request, vec![mark]),
        entry(
            summary.clone(),
            vec![text(&id, &summary.id, "The user asked about parsing.")],
        ),
        entry(unmarked.clone(), vec![text(&id, &unmarked.id, "go on")]),
    ];
    assert_eq!(shown(&row_keys(&messages, false)), [0, 1, 2]);
}
