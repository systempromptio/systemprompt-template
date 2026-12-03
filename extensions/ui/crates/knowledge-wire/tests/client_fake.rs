//! The in-memory client the views and hosts test against.

#![cfg(test)]

use systemprompt_identifiers::UserId;
use systemprompt_knowledge_wire::client::fake::FakeKnowledge;
use systemprompt_knowledge_wire::client::{KnowledgeApi, KnowledgeClientError};
use systemprompt_knowledge_wire::exchange::{
    KnowledgeAnswer, KnowledgeCreate, KnowledgeQuestion, KnowledgeSave, KnowledgeSearchQuery,
    KnowledgeTarget,
};
use systemprompt_knowledge_wire::{
    KnowledgeDocumentMove, KnowledgeGrantChange, KnowledgeLevel, KnowledgeSubject,
    KnowledgeVariantWrite, NewKnowledgeDocument, NewKnowledgeSpace, PropertySchema, RagMode,
};

fn write(title: &str, body: &str) -> KnowledgeVariantWrite {
    KnowledgeVariantWrite {
        title: title.to_owned(),
        description: String::new(),
        body: body.to_owned(),
        front_matter: serde_json::Map::new(),
        properties: std::collections::BTreeMap::new(),
    }
}

async fn seeded() -> (
    FakeKnowledge,
    systemprompt_knowledge_wire::KnowledgeSpaceId,
    systemprompt_knowledge_wire::KnowledgeDocumentId,
) {
    let fake = FakeKnowledge::new(UserId::new("editor"));
    let space = fake
        .create_space(&NewKnowledgeSpace {
            slug: "handbook".into(),
            name: "Handbook".into(),
            default_lang: "en".into(),
            langs: vec!["en".into(), "nl".into()],
            properties: PropertySchema::default(),
        })
        .await
        .unwrap();
    let created = fake
        .create_document(&KnowledgeCreate {
            document: NewKnowledgeDocument {
                space: space.id.clone(),
                parent: None,
                position: None,
                slug: "backups".into(),
                icon: None,
                rag_mode: RagMode::Default,
            },
            lang: "en".into(),
            variant: write("Backups", "Backups are kept for thirty days."),
        })
        .await
        .unwrap();
    (fake, space.id, created.document.id)
}

#[tokio::test]
async fn a_created_document_is_in_the_tree_and_reads_back() {
    let (fake, _, id) = seeded().await;
    let tree = fake.tree(None).await.unwrap();
    assert_eq!(tree.spaces[0].documents[0].title, "Backups");
    let read = fake.read_document(&id, Some("en")).await.unwrap();
    assert_eq!(read.variant.revision, 1);
    assert_eq!(read.variants.len(), 1);
}

#[tokio::test]
async fn a_save_from_a_stale_revision_is_a_conflict_and_changes_nothing() {
    let (fake, _, id) = seeded().await;
    let fresh = KnowledgeSave {
        expected_revision: Some(1),
        variant: write("Backups", "Ninety days."),
    };
    assert_eq!(
        fake.save_variant(&id, "en", &fresh).await.unwrap().revision,
        2
    );
    let stale = KnowledgeSave {
        expected_revision: Some(1),
        variant: write("Backups", "Lost."),
    };
    let error = fake.save_variant(&id, "en", &stale).await.unwrap_err();
    assert!(matches!(error, KnowledgeClientError::RevisionConflict(c) if c.current == 2));
    let revisions = fake.list_revisions(&id, "en").await.unwrap();
    assert_eq!(
        revisions.iter().map(|r| r.number).collect::<Vec<_>>(),
        [2, 1]
    );
}

#[tokio::test]
async fn a_new_language_is_a_second_variant() {
    let (fake, _, id) = seeded().await;
    let save = KnowledgeSave {
        expected_revision: Some(0),
        variant: write("Back-ups", "Dertig dagen."),
    };
    fake.save_variant(&id, "nl", &save).await.unwrap();
    assert_eq!(fake.list_variants(&id).await.unwrap().len(), 2);
    assert_eq!(
        fake.read_document(&id, Some("nl"))
            .await
            .unwrap()
            .variant
            .title,
        "Back-ups"
    );
}

#[tokio::test]
async fn a_move_under_itself_is_refused_and_trash_hides_from_the_tree() {
    let (fake, _, id) = seeded().await;
    let to = KnowledgeDocumentMove {
        parent: Some(id.clone()),
        position: None,
    };
    assert_eq!(
        fake.move_document(&id, &to).await.unwrap_err().key(),
        Some("invalid_move")
    );
    fake.trash_document(&id).await.unwrap();
    assert_eq!(fake.tree(None).await.unwrap().spaces[0].documents.len(), 0);
    fake.restore_document(&id).await.unwrap();
    assert_eq!(fake.tree(None).await.unwrap().spaces[0].documents.len(), 1);
}

#[tokio::test]
async fn search_finds_words_and_answer_cites_the_hit() {
    let (fake, _, id) = seeded().await;
    let query = KnowledgeSearchQuery {
        query: "how long are backups kept".into(),
        ..KnowledgeSearchQuery::default()
    };
    let results = fake.search(&query).await.unwrap();
    assert_eq!(results.hits[0].document, id);
    let question = KnowledgeQuestion {
        question: "backups".into(),
        ..KnowledgeQuestion::default()
    };
    let KnowledgeAnswer::Answered { citations, .. } = fake.answer(&question).await.unwrap() else {
        panic!("the fake answers from its hit");
    };
    assert_eq!(citations[0].number, 1);
    let none = KnowledgeQuestion {
        question: "payroll".into(),
        ..KnowledgeQuestion::default()
    };
    assert!(matches!(
        fake.answer(&none).await.unwrap(),
        KnowledgeAnswer::NotFound { .. }
    ));
}

#[tokio::test]
async fn levels_gate_writes_grants_and_visibility() {
    let (fake, space, id) = seeded().await;
    let grants = [KnowledgeGrantChange {
        subject: KnowledgeSubject::role("support"),
        level: KnowledgeLevel::Read,
    }];
    let panel = fake
        .set_grants(&KnowledgeTarget::Space(space.clone()), &grants)
        .await
        .unwrap();
    assert_eq!(panel.own.len(), 1);
    fake.set_level(KnowledgeLevel::Write);
    let refused = fake
        .set_grants(&KnowledgeTarget::Document(id.clone()), &grants)
        .await
        .unwrap_err();
    assert_eq!(refused.key(), Some("knowledge_forbidden"));
    fake.set_level(KnowledgeLevel::Read);
    let save = KnowledgeSave {
        expected_revision: None,
        variant: write("Backups", "x"),
    };
    assert_eq!(
        fake.save_variant(&id, "en", &save).await.unwrap_err().key(),
        Some("knowledge_forbidden")
    );
    fake.set_level(KnowledgeLevel::NoAccess);
    assert_eq!(
        fake.read_document(&id, None).await.unwrap_err().key(),
        Some("knowledge_not_found")
    );
}

#[tokio::test]
async fn a_chosen_refusal_answers_the_next_call_only_and_calls_are_recorded() {
    let (fake, _, id) = seeded().await;
    fake.refuse_next(503, "search_unavailable");
    let query = KnowledgeSearchQuery {
        query: "backups".into(),
        ..KnowledgeSearchQuery::default()
    };
    assert_eq!(
        fake.search(&query).await.unwrap_err().key(),
        Some("search_unavailable")
    );
    assert!(fake.search(&query).await.is_ok());
    let uploaded = fake
        .upload_asset(&id, "a.txt", b"hi".to_vec())
        .await
        .unwrap();
    assert_eq!(
        fake.download_asset(&uploaded.asset.id).await.unwrap().bytes,
        b"hi"
    );
    assert_eq!(
        fake.calls(),
        [
            "create_space",
            "create_document",
            "search",
            "search",
            "upload_asset",
            "download_asset"
        ]
    );
}
