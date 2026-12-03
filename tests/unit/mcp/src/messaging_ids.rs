//! The messaging identifiers and the extension's identity.

use systemprompt::extension::prelude::Extension;
use systemprompt_messaging::{ChatMessageId, ConversationId, MessagingExtension};

#[test]
fn ids_are_bare_strings_on_the_wire() {
    let id = ConversationId::new("team");
    assert_eq!(serde_json::to_string(&id).unwrap(), "\"team\"");
    let back: ConversationId = serde_json::from_str("\"team\"").unwrap();
    assert_eq!(back, id);
    assert_eq!(id.to_string(), "team");
}

#[test]
fn generated_ids_are_distinct_uuids() {
    let a = ChatMessageId::generate();
    let b = ChatMessageId::generate();
    assert_ne!(a, b);
    assert!(uuid::Uuid::parse_str(a.as_str()).is_ok());
    assert!(uuid::Uuid::parse_str(ConversationId::generate().as_str()).is_ok());
}

#[test]
fn the_extension_is_messaging() {
    assert_eq!(MessagingExtension::ID, "messaging");
    assert_eq!(MessagingExtension.metadata().id, "messaging");
}
