//! An artifact part becomes an artifact row under the part's own key, and
//! the rows' version moves when the artifact's version does.

use std::collections::{BTreeMap, BTreeSet};

use systemprompt_models::session::{
    ArtifactId, ArtifactKind, AssistantMessage, IdClock, Message, MessageWithParts, Part, PartBody,
    SessionId, UserMessage,
};

use super::{RowKind, Source, TranscriptRows};

fn reply(version: u32) -> (Vec<MessageWithParts>, String) {
    let clock = IdClock::new();
    let session = SessionId::mint(&clock);
    let user = UserMessage::new(&clock, session.clone(), "build", "claude-sonnet");
    let mut message = AssistantMessage::new(
        &clock,
        session.clone(),
        user.id.clone(),
        "build",
        "claude-sonnet",
    );
    message.completed_at = Some(message.created_at);
    let body = PartBody::Artifact {
        artifact_id: ArtifactId::new("art_1".to_owned()),
        kind: ArtifactKind::Table,
        title: "Revenue by region".to_owned(),
        version,
    };
    let part = Part::new(&clock, session, message.id.clone(), body);
    let key = part.id.as_str().to_owned();
    let messages = vec![
        MessageWithParts {
            message: Message::User(user),
            parts: Vec::new(),
        },
        MessageWithParts {
            message: Message::Assistant(message),
            parts: vec![part],
        },
    ];
    (messages, key)
}

fn build(messages: &[MessageWithParts]) -> TranscriptRows {
    let (held, first) = (BTreeSet::new(), BTreeMap::new());
    TranscriptRows::build(Source {
        messages,
        records: &[],
        held: &held,
        first_tokens: &first,
        now_ms: 0,
        earlier: 0,
    })
}

#[test]
fn an_artifact_part_is_an_artifact_row_keyed_by_the_part() {
    let (messages, key) = reply(2);
    let rows = build(&messages);
    let row = rows
        .rows
        .iter()
        .find(|r| r.key == key)
        .expect("artifact row");
    assert_eq!(
        row.kind,
        RowKind::Artifact {
            id: "art_1".to_owned(),
            title: "Revenue by region".to_owned(),
            kind: ArtifactKind::Table,
            version: 2,
        }
    );
}

#[test]
fn the_version_moves_with_the_artifact_version() {
    let (mut messages, _) = reply(1);
    let before = build(&messages).version;
    if let Some(PartBody::Artifact { version, .. }) = messages
        .last_mut()
        .and_then(|m| m.parts.first_mut())
        .map(|p| &mut p.body)
    {
        *version = 2;
    }
    assert_ne!(build(&messages).version, before);
}
