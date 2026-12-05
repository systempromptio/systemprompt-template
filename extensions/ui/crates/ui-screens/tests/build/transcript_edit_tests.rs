use systemprompt_engine::store::{PartId, SessionId};
use systemprompt_harness::client::screen::transcript::{
    ModelEffect, append_delta, remove_by, remove_message, remove_part, upsert_message, upsert_part,
};
use systemprompt_models::session::{Message, MessageWithParts, Part, PartBody, UserMessage};

use super::support::{IDS, TestResult};

fn message(session: &SessionId) -> Message {
    Message::User(UserMessage::new(&IDS, session.clone(), "build", "model"))
}

fn text_part(session: &SessionId, message: &Message, text: &str) -> Part {
    Part::new(
        &IDS,
        session.clone(),
        message.id().clone(),
        PartBody::Text {
            text: text.to_owned(),
            synthetic: false,
        },
    )
}

fn text_of(messages: &[MessageWithParts], part: usize) -> TestResult<String> {
    match &messages[0].parts[part].body {
        PartBody::Text { text, .. } => Ok(text.clone()),
        other => Err(format!("expected text, got {other:?}").into()),
    }
}

#[test]
fn effects_merge_to_the_strongest() {
    assert_eq!(
        ModelEffect::Unchanged.merge(ModelEffect::Unchanged),
        ModelEffect::Unchanged
    );
    assert_eq!(
        ModelEffect::Unchanged.merge(ModelEffect::Changed),
        ModelEffect::Changed
    );
    assert_eq!(
        ModelEffect::Changed.merge(ModelEffect::Reload),
        ModelEffect::Reload
    );
}

#[test]
fn messages_are_inserted_in_id_order_and_repeats_change_nothing() {
    let session = SessionId::mint(&IDS);
    let first = message(&session);
    let second = message(&session);
    let mut messages = Vec::new();
    assert_eq!(upsert_message(&mut messages, &second), ModelEffect::Changed);
    assert_eq!(upsert_message(&mut messages, &first), ModelEffect::Changed);
    assert_eq!(
        upsert_message(&mut messages, &first),
        ModelEffect::Unchanged
    );
    assert_eq!(messages[0].message.id(), first.id());
    assert_eq!(messages[1].message.id(), second.id());
}

#[test]
fn a_part_for_an_unknown_message_asks_for_a_reload() {
    let session = SessionId::mint(&IDS);
    let orphan = message(&session);
    let mut messages: Vec<MessageWithParts> = Vec::new();
    assert_eq!(
        upsert_part(&mut messages, &text_part(&session, &orphan, "x")),
        ModelEffect::Reload
    );
}

#[test]
fn an_older_part_does_not_replace_a_newer_one() -> TestResult {
    let session = SessionId::mint(&IDS);
    let owner = message(&session);
    let mut messages = Vec::new();
    upsert_message(&mut messages, &owner);
    let mut newer = text_part(&session, &owner, "abc");
    let mut older = newer.clone();
    newer.updated_at += 10;
    if let PartBody::Text { text, .. } = &mut older.body {
        "ab".clone_into(text);
    }
    assert_eq!(upsert_part(&mut messages, &newer), ModelEffect::Changed);
    assert_eq!(upsert_part(&mut messages, &older), ModelEffect::Unchanged);
    assert_eq!(text_of(&messages, 0)?, "abc");
    Ok(())
}

#[test]
fn deltas_append_to_text_and_ignore_empty_or_unknown_parts() -> TestResult {
    let session = SessionId::mint(&IDS);
    let owner = message(&session);
    let part = text_part(&session, &owner, "he");
    let mut messages = Vec::new();
    upsert_message(&mut messages, &owner);
    upsert_part(&mut messages, &part);
    assert_eq!(
        append_delta(&mut messages, owner.id(), &part.id, "llo"),
        Some(ModelEffect::Changed)
    );
    assert_eq!(
        append_delta(&mut messages, owner.id(), &part.id, ""),
        Some(ModelEffect::Unchanged)
    );
    assert_eq!(
        append_delta(&mut messages, owner.id(), &PartId::mint(&IDS), "x"),
        None
    );
    assert_eq!(text_of(&messages, 0)?, "hello");
    Ok(())
}

#[test]
fn removals_take_parts_and_messages_out_once() {
    let session = SessionId::mint(&IDS);
    let owner = message(&session);
    let part = text_part(&session, &owner, "x");
    let mut messages = Vec::new();
    upsert_message(&mut messages, &owner);
    upsert_part(&mut messages, &part);
    assert_eq!(
        remove_part(&mut messages, owner.id(), &part.id),
        ModelEffect::Changed
    );
    assert_eq!(
        remove_part(&mut messages, owner.id(), &part.id),
        ModelEffect::Unchanged
    );
    assert_eq!(
        remove_message(&mut messages, owner.id()),
        ModelEffect::Changed
    );
    assert_eq!(
        remove_message(&mut messages, owner.id()),
        ModelEffect::Unchanged
    );
    let mut list = vec![1, 2, 3];
    assert_eq!(remove_by(&mut list, |n| *n == 2), ModelEffect::Changed);
    assert_eq!(remove_by(&mut list, |n| *n == 2), ModelEffect::Unchanged);
}
