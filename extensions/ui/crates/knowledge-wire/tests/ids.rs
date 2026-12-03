//! The knowledge identifiers keep the core shape: UUID text, validated at the
//! edge.

#![cfg(test)]

use systemprompt_knowledge_wire::{KnowledgeDocumentId, KnowledgeSpaceId};

const UUID: &str = "8d3c1f0a-6b2e-4c4f-9a51-2f6f3f0c7e11";

#[test]
fn an_id_serialises_as_its_bare_text() {
    let id = KnowledgeDocumentId::new(UUID);
    assert_eq!(serde_json::to_string(&id).unwrap(), format!("\"{UUID}\""));
    assert_eq!(id.as_str(), UUID);
    assert_eq!(id.to_string(), UUID);
}

#[test]
fn a_uuid_parses_and_anything_else_is_refused() {
    assert!(KnowledgeSpaceId::try_new(UUID).is_ok());
    assert!(KnowledgeSpaceId::try_new("handbook").is_err());
    assert!(serde_json::from_str::<KnowledgeSpaceId>("\"handbook\"").is_err());
    assert!(serde_json::from_str::<KnowledgeSpaceId>(&format!("\"{UUID}\"")).is_ok());
}
