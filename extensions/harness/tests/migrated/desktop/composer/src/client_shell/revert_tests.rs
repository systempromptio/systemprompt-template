//! A revert hides the prompt it names and everything after it, and the text an
//! undo puts back in the composer is the prompt's own text.

use systemprompt_engine::store::{MessageWithParts, PartBody, RevertMarker, SessionId};
use systemprompt_harness::client::screen::session_header::HeaderState;
use systemprompt_harness_views::state::session_model::{SessionModel, Snapshot};
use systemprompt_harness_views::transcript::rows::plain_text;

use crate::transcript_client::fixtures::{assistant, entry, loaded, part, text, user};

fn exchange(id: &SessionId) -> Vec<MessageWithParts> {
    let first = user(id);
    let first_reply = assistant(id, &first.id);
    let second = user(id);
    let second_reply = assistant(id, &second.id);
    vec![
        entry(first.clone(), vec![text(id, &first.id, "Read the parser")]),
        entry(
            first_reply.clone(),
            vec![text(id, &first_reply.id, "It reads.")],
        ),
        entry(second.clone(), vec![text(id, &second.id, "Fix the bug")]),
        entry(
            second_reply.clone(),
            vec![text(id, &second_reply.id, "Fixed it.")],
        ),
    ]
}

fn with_messages(
    id: &SessionId,
    messages: Vec<MessageWithParts>,
    revert: Option<RevertMarker>,
) -> SessionModel {
    let mut model = loaded(id);
    let mut session = model.session.clone();
    if let Some(session) = session.as_mut() {
        session.revert = revert;
    }
    model.load(Snapshot {
        session,
        messages,
        todos: Vec::new(),
        permissions: Vec::new(),
        questions: Vec::new(),
        status: systemprompt_engine::run::RunStatus::Idle,
    });
    model
}

#[test]
fn without_a_revert_every_message_shows_and_nothing_is_reverted() {
    let id = SessionId::mint(&crate::IDS);
    let model = with_messages(&id, exchange(&id), None);
    assert!(matches!(model.header(), HeaderState::Ready(header) if !header.reverted));
    assert_eq!(model.visible_messages().len(), 4);
}

#[test]
fn a_revert_hides_the_prompt_it_names_and_everything_after_it() {
    let id = SessionId::mint(&crate::IDS);
    let messages = exchange(&id);
    let marker = RevertMarker {
        message_id: messages[2].message.id().clone(),
        part_id: None,
        snapshot: None,
        diff: None,
    };
    let model = with_messages(&id, messages.clone(), Some(marker));
    assert!(matches!(model.header(), HeaderState::Ready(header) if header.reverted));
    assert_eq!(model.visible_messages(), &messages[..2]);
    let last = model
        .last_user_message()
        .map(|entry| entry.message.id().clone());
    assert_eq!(last, Some(messages[0].message.id().clone()));
}

#[test]
fn the_text_an_undo_puts_back_is_the_prompts_text_without_its_attachments() {
    let id = SessionId::mint(&crate::IDS);
    let prompt = user(&id);
    let attached = part(
        &id,
        &prompt.id,
        PartBody::File {
            mime: "text/plain".to_owned(),
            name: Some("note.rs".to_owned()),
            url: "file:///work/note.rs".to_owned(),
        },
    );
    let message = entry(
        prompt.clone(),
        vec![
            text(&id, &prompt.id, "Fix the bug"),
            attached,
            text(&id, &prompt.id, " in parse "),
        ],
    );
    assert_eq!(plain_text(&message), "Fix the bug\n\nin parse");
}
