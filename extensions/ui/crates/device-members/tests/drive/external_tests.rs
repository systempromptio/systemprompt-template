use serde_json::json;
use systemprompt_drive::ListQuery;
use systemprompt_drive::client::{InviteRequest, PublicLinkRequest};
use systemprompt_identifiers::{ContextId, DocumentCommentId, UserId};
use systemprompt_models::documents::AccessLevel;
use systemprompt_models::documents::client::DriveScope;

use crate::members::drive::fixtures::{
    COMMENT, CONTEXT, INVITE, LINK, OTHER, comment, document, id, invite, link, person,
};
use crate::members::drive::support::{DOC, FakeInstance, FakeResponse, USER, document_id};

#[tokio::test]
async fn public_links_are_listed_made_and_revoked() {
    let fake = FakeInstance::start(|request| match request.method() {
        "GET" => FakeResponse::json(200, &json!({ "links": [link()] })),
        "POST" => FakeResponse::json(
            201,
            &json!({ "link": link(), "token": "tok", "path": "/p/tok" }),
        ),
        _ => FakeResponse::status(204),
    })
    .await;
    let drive = fake.drive();
    let doc = document_id(DOC);
    assert_eq!(drive.public_links(&doc).await.unwrap().len(), 1);
    assert_eq!(
        fake.last().path(),
        format!("/api/v1/documents/{DOC}/public-links")
    );
    let request = PublicLinkRequest {
        password: None,
        days: Some(7),
    };
    let made = drive.create_public_link(&doc, &request).await.unwrap();
    assert_eq!(made.token, "tok");
    assert_eq!(fake.last().json(), json!({ "days": 7 }));
    drive.revoke_public_link(&doc, &id(LINK)).await.unwrap();
    let sent = fake.last();
    assert_eq!(sent.method(), "DELETE");
    assert_eq!(
        sent.path(),
        format!("/api/v1/documents/{DOC}/public-links/{LINK}")
    );
}

#[tokio::test]
async fn invites_are_listed_made_and_revoked() {
    let fake = FakeInstance::start(|request| match request.method() {
        "GET" => FakeResponse::json(200, &json!({ "invites": [invite()] })),
        "POST" => FakeResponse::json(
            201,
            &json!({ "invite": invite(), "token": "tok", "path": "/i/tok" }),
        ),
        _ => FakeResponse::status(204),
    })
    .await;
    let drive = fake.drive();
    let doc = document_id(DOC);
    let listed = drive.invites(&doc).await.unwrap();
    assert_eq!(listed[0].level, AccessLevel::Comment);
    let request = InviteRequest {
        email: "bob@example.com".to_owned(),
        level: AccessLevel::Comment,
        days: None,
    };
    let made = drive.create_invite(&doc, &request).await.unwrap();
    assert_eq!(made.path, "/i/tok");
    assert_eq!(
        fake.last().json(),
        json!({ "email": "bob@example.com", "level": "comment" })
    );
    drive.revoke_invite(&doc, &id(INVITE)).await.unwrap();
    assert_eq!(
        fake.last().path(),
        format!("/api/v1/documents/{DOC}/invites/{INVITE}")
    );
}

#[tokio::test]
async fn a_revoke_that_answers_ok_with_a_body_is_refused() {
    let fake = FakeInstance::start(|_| FakeResponse::json(200, &json!({}))).await;
    let refused = fake
        .drive()
        .revoke_invite(&document_id(DOC), &id(INVITE))
        .await;
    assert!(refused.is_err());
}

#[tokio::test]
async fn grants_are_listed() {
    let grant = json!({
        "grant_id": "g1",
        "subject_kind": "user",
        "subject_value": USER,
        "level": "edit",
        "granted_by": USER,
        "granted_at": "t"
    });
    let fake =
        FakeInstance::start(move |_| FakeResponse::json(200, &json!({ "grants": [grant] }))).await;
    let grants = fake.drive().grants(&document_id(DOC)).await.unwrap();
    assert_eq!(grants[0].grant_id, "g1");
    assert_eq!(
        fake.last().path(),
        format!("/api/v1/documents/{DOC}/grants")
    );
}

#[tokio::test]
async fn people_are_found_by_text_and_by_id() {
    let fake =
        FakeInstance::start(|_| FakeResponse::json(200, &json!({ "people": [person()] }))).await;
    let drive = fake.drive();
    let doc = document_id(DOC);
    let found = drive.find_people("ad", Some(5), Some(&doc)).await.unwrap();
    assert_eq!(found[0].name.as_deref(), Some("Ada"));
    let sent = fake.last();
    assert_eq!(sent.path(), "/api/v1/documents/people");
    assert!(sent.query().contains("query=ad"));
    assert!(sent.query().contains("limit=5"));
    assert!(sent.query().contains(&format!("document_id={DOC}")));
    let users: Vec<UserId> = vec![id(USER), id(OTHER)];
    drive.people(&users, None).await.unwrap();
    assert!(
        fake.last()
            .query()
            .contains(&format!("ids={USER}%2C{OTHER}"))
    );
}

#[tokio::test]
async fn no_people_asked_sends_nothing() {
    let fake = FakeInstance::start(|_| FakeResponse::status(500)).await;
    assert!(fake.drive().people(&[], None).await.unwrap().is_empty());
    assert!(fake.requests().is_empty());
}

#[tokio::test]
async fn a_reply_names_its_parent_and_conversation() {
    let fake = FakeInstance::start(|_| FakeResponse::json(201, &comment())).await;
    let parent: DocumentCommentId = id(COMMENT);
    let context: ContextId = id(CONTEXT);
    fake.drive()
        .reply(&document_id(DOC), &parent, "agreed", Some(&context))
        .await
        .unwrap();
    let sent = fake.last();
    assert_eq!(sent.path(), format!("/api/v1/documents/{DOC}/comments"));
    assert_eq!(sent.json()["parent_id"], json!(COMMENT));
    assert_eq!(sent.json()["body"], json!("agreed"));
    assert_eq!(sent.header("x-context-id"), Some(CONTEXT));
}

#[tokio::test]
async fn a_comment_is_reopened() {
    let fake = FakeInstance::start(|_| FakeResponse::json(200, &comment())).await;
    fake.drive()
        .reopen_comment(&document_id(DOC), &id(COMMENT))
        .await
        .unwrap();
    let sent = fake.last();
    assert_eq!(sent.method(), "POST");
    assert_eq!(
        sent.path(),
        format!("/api/v1/documents/{DOC}/comments/{COMMENT}/reopen")
    );
}

#[tokio::test]
async fn a_conversations_documents_are_listed_by_context_scope() {
    let fake = FakeInstance::start(|_| {
        FakeResponse::json(
            200,
            &json!({ "documents": [document()], "next_cursor": "c2" }),
        )
    })
    .await;
    let context: ContextId = id(CONTEXT);
    let listing = fake
        .drive()
        .conversation_documents(&context, Some("c1"))
        .await
        .unwrap();
    assert_eq!(listing.documents.len(), 1);
    assert_eq!(listing.next_cursor.as_deref(), Some("c2"));
    let query = fake.last().query().to_owned();
    assert!(query.contains("scope=context"));
    assert!(query.contains(&format!("context_id={CONTEXT}")));
    assert!(query.contains("cursor=c1"));
}

#[tokio::test]
async fn the_context_scope_carries_its_conversation_in_a_listing() {
    let fake = FakeInstance::start(|_| FakeResponse::json(200, &json!({}))).await;
    let scope = DriveScope::Context(id(CONTEXT));
    assert_eq!(scope.as_str(), "context");
    fake.drive()
        .list_documents(&ListQuery {
            scope,
            ..ListQuery::default()
        })
        .await
        .unwrap();
    assert!(
        fake.last()
            .query()
            .contains(&format!("context_id={CONTEXT}"))
    );
    fake.drive()
        .list_documents(&ListQuery::default())
        .await
        .unwrap();
    assert!(!fake.last().query().contains("context_id"));
}

#[tokio::test]
async fn an_unknown_conversation_is_an_error() {
    let fake =
        FakeInstance::start(|_| FakeResponse::json(422, &json!({ "error": "unknown_context" })))
            .await;
    let refused = fake
        .drive()
        .conversation_documents(&id(CONTEXT), None)
        .await;
    assert!(refused.is_err());
}
