//! The HTTP client against a stub instance over a local socket.

#![cfg(test)]

use std::sync::Arc;

use axum::extract::State;
use axum::http::{StatusCode, header};
use axum::response::IntoResponse;
use axum::routing::{get, put};
use axum::{Json, Router};
use systemprompt_identifiers::{SessionToken, UserId};
use systemprompt_knowledge_wire::client::fake::FakeKnowledge;
use systemprompt_knowledge_wire::client::{
    KnowledgeApi, KnowledgeClient, KnowledgeClientError, refusal,
};
use systemprompt_knowledge_wire::exchange::{
    KnowledgeCreate, KnowledgeRevisionConflict, KnowledgeSave, KnowledgeTarget,
};
use systemprompt_knowledge_wire::{
    KnowledgeAssetId, KnowledgeDocumentId, KnowledgeVariantWrite, NewKnowledgeDocument,
    NewKnowledgeSpace, PropertySchema, RagMode, paths,
};

const ASSET: &str = "8d3c1f0a-6b2e-4c4f-9a51-2f6f3f0c7e11";

fn write(title: &str) -> KnowledgeVariantWrite {
    KnowledgeVariantWrite {
        title: title.to_owned(),
        description: String::new(),
        body: "body".to_owned(),
        front_matter: serde_json::Map::new(),
        properties: std::collections::BTreeMap::new(),
    }
}

async fn seeded() -> (Arc<FakeKnowledge>, KnowledgeDocumentId) {
    let fake = FakeKnowledge::new(UserId::new("editor"));
    let space = fake
        .create_space(&NewKnowledgeSpace {
            slug: "handbook".into(),
            name: "Handbook".into(),
            default_lang: "en".into(),
            langs: vec!["en".into()],
            properties: PropertySchema::default(),
        })
        .await
        .unwrap();
    let read = fake
        .create_document(&KnowledgeCreate {
            document: NewKnowledgeDocument {
                space: space.id,
                parent: None,
                position: None,
                slug: "backups".into(),
                icon: None,
                rag_mode: RagMode::default(),
            },
            lang: "en".into(),
            variant: write("Backups"),
        })
        .await
        .unwrap();
    (Arc::new(fake), read.document.id)
}

async fn tree(State(fake): State<Arc<FakeKnowledge>>) -> impl IntoResponse {
    Json(fake.tree(Some("en")).await.unwrap())
}

async fn document(State(fake): State<Arc<FakeKnowledge>>) -> impl IntoResponse {
    let listed = fake.tree(None).await.unwrap();
    let id = listed.spaces[0].documents[0].document.id.clone();
    Json(fake.read_document(&id, None).await.unwrap())
}

async fn conflict() -> impl IntoResponse {
    let details = serde_json::to_string(&KnowledgeRevisionConflict {
        expected: 1,
        current: 3,
    })
    .unwrap();
    let body = serde_json::json!({
        "message": "the variant moved on",
        "error_key": "revision_conflict",
        "details": details,
    });
    (StatusCode::CONFLICT, Json(body))
}

async fn forbidden() -> impl IntoResponse {
    let body = serde_json::json!({"message": "no", "error_key": "knowledge_forbidden"});
    (StatusCode::FORBIDDEN, Json(body))
}

async fn asset() -> impl IntoResponse {
    ([(header::CONTENT_TYPE, "text/html")], b"<p>".to_vec())
}

async fn serve(fake: Arc<FakeKnowledge>) -> KnowledgeClient {
    let installed = rustls::crypto::ring::default_provider().install_default();
    assert!(installed.is_ok() || rustls::crypto::CryptoProvider::get_default().is_some());
    let routes = Router::new()
        .route(paths::TREE, get(tree))
        .route(paths::DOCUMENT, get(document))
        .route(paths::DOCUMENT_VARIANT, put(conflict))
        .route(paths::DOCUMENT_ACCESS, get(forbidden))
        .route(paths::ASSET, get(asset))
        .route(paths::ASSET_STREAM, get(asset));
    let app = Router::new()
        .nest(paths::KNOWLEDGE_BASE, routes)
        .with_state(fake);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    KnowledgeClient::new(
        &format!("http://{address}"),
        SessionToken::new("token"),
        reqwest::Client::new(),
    )
    .unwrap()
}

#[tokio::test]
async fn the_client_reads_the_tree_and_a_document() {
    let (fake, id) = seeded().await;
    let client = serve(fake).await;
    let listed = client.tree(Some("en")).await.unwrap();
    assert_eq!(listed.spaces.len(), 1);
    let read = client.read_document(&id, None).await.unwrap();
    assert_eq!(read.document.id, id);
    assert_eq!(read.variant.title, "Backups");
}

#[tokio::test]
async fn a_stale_save_comes_back_as_a_revision_conflict() {
    let (fake, id) = seeded().await;
    let client = serve(fake).await;
    let save = KnowledgeSave {
        expected_revision: Some(1),
        variant: write("Backups"),
    };
    let error = client.save_variant(&id, "en", &save).await.unwrap_err();
    assert!(matches!(
        error,
        KnowledgeClientError::RevisionConflict(KnowledgeRevisionConflict {
            expected: 1,
            current: 3
        })
    ));
}

#[tokio::test]
async fn a_refusal_carries_its_status_and_key() {
    let (fake, id) = seeded().await;
    let client = serve(fake).await;
    let error = client
        .access(&KnowledgeTarget::Document(id))
        .await
        .unwrap_err();
    assert_eq!(error.key(), Some("knowledge_forbidden"));
    assert!(matches!(
        error,
        KnowledgeClientError::Refused { status: 403, .. }
    ));
}

#[tokio::test]
async fn a_file_downloads_whole_and_in_chunks() {
    use futures::StreamExt;
    let (fake, _) = seeded().await;
    let client = serve(fake).await;
    let file = client
        .download_asset(&KnowledgeAssetId::new(ASSET))
        .await
        .unwrap();
    assert_eq!(file.mimetype, "text/html");
    assert_eq!(file.bytes, b"<p>");
    let mut download = client
        .download_asset_stream(&KnowledgeAssetId::new(ASSET))
        .await
        .unwrap();
    let mut bytes = Vec::new();
    while let Some(chunk) = download.body.next().await {
        bytes.extend_from_slice(&chunk.unwrap());
    }
    assert_eq!(bytes, b"<p>");
}

#[test]
fn a_body_that_is_no_envelope_is_kept_as_the_message() {
    let error = refusal(502, b"bad gateway");
    assert!(matches!(
        error,
        KnowledgeClientError::Refused { status: 502, key: None, ref message } if message == "bad gateway"
    ));
}

#[test]
fn a_taken_slug_comes_back_typed() {
    let error = refusal(
        409,
        br#"{"message":"the slug `hr` is already taken here","error_key":"slug_taken"}"#,
    );
    assert_eq!(error.key(), Some("slug_taken"));
    assert!(matches!(
        error,
        KnowledgeClientError::SlugTaken { ref message } if message.contains("hr")
    ));
}

#[test]
fn the_console_goes_to_the_kernel_admin_base() {
    assert_eq!(paths::ADMIN_KNOWLEDGE_BASE, "/api/v1/admin/knowledge");
    assert_eq!(paths::CONSOLE, "/console");
    assert_eq!(paths::REINDEX, "/reindex");
}
