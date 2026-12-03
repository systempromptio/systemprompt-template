//! How a message was posted, decided from the request's actor, and the mode a
//! conversation is in from the latest kind of each recent author.

use systemprompt::identifiers::AgentName;
use systemprompt::models::auth::RequestActor;
use systemprompt_messaging::rules::{
    AuthorKind, ConversationMode, PostedBy, agent_posted_by, conversation_mode, posted_by,
};

fn agent(name: &str, attended: bool) -> RequestActor {
    RequestActor::Agent {
        name: AgentName::new(name),
        attended,
    }
}

#[test]
fn a_person_in_an_app_posts_as_a_person() {
    assert_eq!(
        posted_by(&RequestActor::Human),
        PostedBy {
            kind: AuthorKind::Person,
            agent_label: None
        }
    );
}

#[test]
fn any_agent_credential_posts_as_that_agent_attended_or_not() {
    for attended in [true, false] {
        let by = posted_by(&agent("farm:run-7", attended));
        assert_eq!(by.kind, AuthorKind::Agent);
        assert_eq!(by.agent_label.as_deref(), Some("farm:run-7"));
    }
}

#[test]
fn a_tool_call_is_always_an_agent() {
    let by = agent_posted_by(&RequestActor::Human);
    assert_eq!(by.kind, AuthorKind::Agent);
    assert_eq!(by.agent_label.as_deref(), Some("agent"));
    let named = agent_posted_by(&agent("claude-code", true));
    assert_eq!(named.agent_label.as_deref(), Some("claude-code"));
}

#[test]
fn author_kind_round_trips_its_column_and_wire_names() {
    for kind in [AuthorKind::Person, AuthorKind::Agent] {
        assert_eq!(AuthorKind::from_column(kind.as_str()), kind);
        assert_eq!(serde_json::to_value(kind).unwrap(), kind.as_str());
    }
    assert_eq!(AuthorKind::from_column("unexpected"), AuthorKind::Person);
}

#[test]
fn no_agent_backed_author_is_h2h() {
    assert_eq!(conversation_mode(&[]), ConversationMode::H2h);
    assert_eq!(
        conversation_mode(&[AuthorKind::Person]),
        ConversationMode::H2h
    );
    assert_eq!(
        conversation_mode(&[AuthorKind::Person, AuthorKind::Person, AuthorKind::Person]),
        ConversationMode::H2h
    );
}

#[test]
fn one_side_through_an_agent_is_a2h() {
    assert_eq!(
        conversation_mode(&[AuthorKind::Agent]),
        ConversationMode::A2h
    );
    assert_eq!(
        conversation_mode(&[AuthorKind::Agent, AuthorKind::Person]),
        ConversationMode::A2h
    );
    assert_eq!(
        conversation_mode(&[AuthorKind::Agent, AuthorKind::Agent, AuthorKind::Person]),
        ConversationMode::A2h
    );
}

#[test]
fn every_side_through_an_agent_is_a2a() {
    assert_eq!(
        conversation_mode(&[AuthorKind::Agent, AuthorKind::Agent]),
        ConversationMode::A2a
    );
    assert_eq!(
        conversation_mode(&[AuthorKind::Agent, AuthorKind::Agent, AuthorKind::Agent]),
        ConversationMode::A2a
    );
}

#[test]
fn modes_have_their_wire_names() {
    assert_eq!(serde_json::to_value(ConversationMode::H2h).unwrap(), "h2h");
    assert_eq!(serde_json::to_value(ConversationMode::A2h).unwrap(), "a2h");
    assert_eq!(serde_json::to_value(ConversationMode::A2a).unwrap(), "a2a");
    assert_eq!(ConversationMode::default(), ConversationMode::H2h);
}
