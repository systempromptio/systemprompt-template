//! What the transcript reads from a message for the docks' neighbours: the
//! text a reverted prompt hands back to the composer, and what the row of a
//! question call says.

use serde_json::json;
use systemprompt_engine::store::{
    Message, MessageWithParts, Part, PartBody, SessionId, ToolState, UserMessage,
};
use systemprompt_harness_views::transcript::rows::plain_text;
use systemprompt_harness_views::transcript::tool_info::{ToolKind, summarize};

use crate::TestResult;

#[test]
fn a_reverted_prompt_hands_back_its_own_text_without_what_was_added_to_it() {
    let session = SessionId::mint(&crate::IDS);
    let prompt = UserMessage::new(&crate::IDS, session.clone(), "build", "model");
    let part = |text: &str, synthetic: bool| {
        Part::new(
            &crate::IDS,
            session.clone(),
            prompt.id.clone(),
            PartBody::Text {
                text: text.to_owned(),
                synthetic,
            },
        )
    };
    let parts = vec![
        part("  Read the parser \n", false),
        part("the contents of an attached file", true),
        part("then fix it", false),
    ];
    let entry = MessageWithParts {
        message: Message::from(prompt),
        parts,
    };
    assert_eq!(plain_text(&entry), "Read the parser\n\nthen fix it");
}

#[test]
#[ignore = "parity ledger: the row of a question call shows its kind and the engine's title only; it reads neither the questions asked nor the answers given"]
fn the_row_of_a_question_call_names_what_was_asked() -> TestResult {
    let call: ToolState = serde_json::from_value(json!({
        "status": "running",
        "input": { "questions": [{ "question": "Which target?", "options": [] }] },
        "started": 1
    }))?;
    let summary = summarize("question", &call);
    assert_eq!(summary.kind, ToolKind::Question);
    assert!(summary.subject.is_some());
    Ok(())
}
