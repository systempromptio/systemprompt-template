use serde_json::json;
use systemprompt_drive::EditOutcome;
use systemprompt_identifiers::{DocumentFolderId, UserId};

use crate::members::drive::fixtures::{CONTEXT, FOLDER, OTHER, document, folder, id, revision};
use crate::members::drive::support::{
    DOC, FakeInstance, FakeResponse, REV, document_id, revision_id,
};

#[tokio::test]
async fn renaming_sends_only_the_name() {
    let fake = FakeInstance::start(|_| FakeResponse::json(200, &document())).await;
    let renamed = fake
        .drive()
        .rename(&document_id(DOC), "Plan")
        .await
        .unwrap();
    assert_eq!(renamed.name, "Plan");
    let sent = fake.last();
    assert_eq!(sent.method(), "PATCH");
    assert_eq!(sent.path(), format!("/api/v1/documents/{DOC}"));
    assert_eq!(sent.json(), json!({ "name": "Plan" }));
}

#[tokio::test]
async fn moving_names_the_folder_or_the_root() {
    let fake = FakeInstance::start(|_| FakeResponse::json(200, &document())).await;
    let folder_id: DocumentFolderId = id(FOLDER);
    fake.drive()
        .move_document(&document_id(DOC), Some(&folder_id))
        .await
        .unwrap();
    assert_eq!(fake.last().json(), json!({ "folder_id": FOLDER }));
    fake.drive()
        .move_document(&document_id(DOC), None)
        .await
        .unwrap();
    assert_eq!(fake.last().json(), json!({ "folder_id": null }));
}

#[tokio::test]
async fn folders_are_renamed_and_moved() {
    let fake = FakeInstance::start(|_| FakeResponse::json(200, &folder())).await;
    let folder_id: DocumentFolderId = id(FOLDER);
    let drive = fake.drive();
    let renamed = drive.rename_folder(&folder_id, "Reports").await.unwrap();
    assert_eq!(renamed.name, "Reports");
    let sent = fake.last();
    assert_eq!(sent.method(), "PATCH");
    assert_eq!(sent.path(), format!("/api/v1/document-folders/{FOLDER}"));
    assert_eq!(sent.json(), json!({ "name": "Reports" }));
    drive.move_folder(&folder_id, None).await.unwrap();
    assert_eq!(fake.last().json(), json!({ "parent_id": null }));
}

#[tokio::test]
async fn trash_takes_an_empty_answer_and_untrash_a_document() {
    let fake = FakeInstance::start(|request| match request.method() {
        "DELETE" => FakeResponse::status(204),
        _ => FakeResponse::json(200, &document()),
    })
    .await;
    let drive = fake.drive();
    drive.trash(&document_id(DOC)).await.unwrap();
    let sent = fake.last();
    assert_eq!(sent.method(), "DELETE");
    assert_eq!(sent.path(), format!("/api/v1/documents/{DOC}"));
    let back = drive.untrash(&document_id(DOC)).await.unwrap();
    assert_eq!(back.id, document_id(DOC));
    let sent = fake.last();
    assert_eq!(sent.method(), "POST");
    assert_eq!(sent.path(), format!("/api/v1/documents/{DOC}/untrash"));
}

#[tokio::test]
async fn trash_reports_a_refusal() {
    let fake = FakeInstance::start(|_| FakeResponse::status(403)).await;
    assert!(fake.drive().trash(&document_id(DOC)).await.is_err());
}

#[tokio::test]
async fn a_copy_names_its_conversation() {
    let fake = FakeInstance::start(|_| {
        FakeResponse::json(
            201,
            &json!({ "document": document(), "revision": revision() }),
        )
    })
    .await;
    let context = id(CONTEXT);
    let made = fake
        .drive()
        .copy(&document_id(DOC), Some("Plan copy"), None, Some(&context))
        .await
        .unwrap();
    assert_eq!(made.revision.id, revision_id(REV));
    let sent = fake.last();
    assert_eq!(sent.path(), format!("/api/v1/documents/{DOC}/copy"));
    assert_eq!(sent.json(), json!({ "name": "Plan copy" }));
    assert_eq!(sent.header("x-context-id"), Some(CONTEXT));
}

#[tokio::test]
async fn a_transfer_names_the_new_owner() {
    let fake = FakeInstance::start(|_| FakeResponse::json(200, &document())).await;
    let to: UserId = id(OTHER);
    fake.drive().transfer(&document_id(DOC), &to).await.unwrap();
    let sent = fake.last();
    assert_eq!(sent.path(), format!("/api/v1/documents/{DOC}/transfer"));
    assert_eq!(sent.json(), json!({ "transfer_to": OTHER }));
}

#[tokio::test]
async fn a_restore_is_one_edit_based_on_the_head() {
    let fake =
        FakeInstance::start(|_| FakeResponse::json(200, &json!({ "revision": revision() }))).await;
    let head = revision_id(REV);
    let outcome = fake
        .drive()
        .restore(&document_id(DOC), &revision_id(REV), Some(&head), None)
        .await
        .unwrap();
    assert!(matches!(outcome, EditOutcome::Landed(_)));
    let sent = fake.last();
    assert_eq!(sent.path(), format!("/api/v1/documents/{DOC}/edits"));
    let body = sent.json();
    assert_eq!(body["base_revision"], json!(REV));
    assert_eq!(body["message"], json!("restore"));
    assert_eq!(body["ops"].as_array().unwrap().len(), 1);
}
