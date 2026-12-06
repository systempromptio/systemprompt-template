// The Drive against core's scripted instance: the list read, a folder
// entered and left, a document renamed, trashed and put back, a folder
// made, and a file uploaded, opened, read and commented on, all through the
// section's intents and the live client.

use systemprompt_identifiers::{DocumentFolderId, DocumentId, DocumentRevisionId, UserId};
use systemprompt_models::documents::client::{
    DriveDetail, DriveDocument, DriveFolder, DriveRevision,
};
use systemprompt_scripted_instance::{DocumentScript, ScriptedInstance};
use systemprompt_ui_phone::components::theme::rune::{Runtime, TextEdit};
use systemprompt_ui_phone::state::drive::PickedFile;
use systemprompt_ui_phone::{Destination, PhoneState};
use systemprompt_ui_sections::drive::model::DriveScope;
use systemprompt_ui_sections::drive::{DriveBody, DriveIntent};
use systemprompt_ui_sections::row::RowRef;

use std::sync::Arc;

use systemprompt_ui_phone::MemoryPlatform;

use crate::flows::{phone_on, sign_in, until};

const ROADMAP: &str = "00000000-0000-4000-8000-0000000000d1";
const BUDGET: &str = "00000000-0000-4000-8000-0000000000d2";
const PLANS: &str = "00000000-0000-4000-8000-0000000000f1";
const AT: &str = "2026-11-29T09:00:00Z";

fn at(id: &str) -> RowRef {
    RowRef(id.to_owned())
}

fn revision(n: u8) -> DocumentRevisionId {
    DocumentRevisionId::try_new(format!("00000000-0000-4000-8000-0000000000a{n}"))
        .expect("a revision id")
}

fn detail(id: &str, name: &str, n: u8) -> DriveDetail {
    let id = DocumentId::try_new(id).expect("a document id");
    let owner = UserId::new("u1");
    DriveDetail {
        document: DriveDocument {
            id: id.clone(),
            folder_id: None,
            name: name.to_owned(),
            format: "markdown".to_owned(),
            mime_type: "text/markdown".to_owned(),
            head_revision_id: revision(n),
            template_id: None,
            owner_user_id: owner.clone(),
            created_at: AT.to_owned(),
            updated_at: AT.to_owned(),
            size_bytes: None,
            my_access: Some("own".to_owned()),
        },
        head: DriveRevision {
            id: revision(n),
            document_id: id,
            parent_revision_id: None,
            content_sha256: "0".repeat(64),
            author_user_id: owner,
            actor_kind: "user".to_owned(),
            origin_kind: "ui".to_owned(),
            message: None,
            created_at: AT.to_owned(),
        },
        my_access: "own".to_owned(),
        folder_path: None,
    }
}

#[expect(
    clippy::future_not_send,
    reason = "the test drives its runtime on one thread"
)]
async fn entered(instance: &ScriptedInstance) -> Runtime<PhoneState> {
    let (mut rt, platform) = phone_on(instance, Arc::new(MemoryPlatform::new(true)));
    sign_in(&mut rt, &platform, instance).await;
    rt.update(|s, _| {
        s.go(Destination::Documents);
        s.drive_intent(DriveIntent::Show(DriveScope::Mine));
    });
    until(&mut rt, "the Drive listed", |s| {
        s.drive.entries.as_ref().is_some_and(|rows| rows.len() == 3)
    })
    .await;
    rt
}

fn names(state: &PhoneState) -> Vec<String> {
    state
        .drive
        .shown()
        .into_iter()
        .map(|entry| entry.name)
        .collect()
}

async fn started() -> ScriptedInstance {
    ScriptedInstance::builder()
        .document_folder(DriveFolder {
            id: DocumentFolderId::try_new(PLANS).expect("a folder id"),
            parent_id: None,
            name: "Plans".to_owned(),
            owner_user_id: UserId::new("u1"),
            agent_edit_policy: None,
            created_at: AT.to_owned(),
            updated_at: AT.to_owned(),
        })
        .attachment_limits(systemprompt_models::bridge::clients::AttachmentLimits {
            max_bytes: 1 << 20,
            allowed_types: vec!["text/*".to_owned()],
        })
        .phone_document(DocumentScript::new(detail(ROADMAP, "Roadmap", 1)))
        .phone_document(DocumentScript::new(detail(BUDGET, "Budget", 2)))
        .start()
        .await
        .expect("the instance starts")
}

#[tokio::test(flavor = "multi_thread")]
async fn the_drive_lists_enters_a_folder_renames_trashes_and_restores() {
    let instance = started().await;
    let mut rt = Box::pin(entered(&instance)).await;
    assert!(rt.state.drive.failed.is_none());

    rt.update(|s, _| s.drive_intent(DriveIntent::Open(at(PLANS))));
    until(&mut rt, "the folder read", |s| {
        s.drive.trail.len() == 1 && s.drive.entries.as_ref().is_some_and(Vec::is_empty)
    })
    .await;
    rt.update(|s, _| s.drive_intent(DriveIntent::Up));
    until(&mut rt, "the top read again", |s| {
        s.drive.entries.as_ref().is_some_and(|rows| rows.len() == 3)
    })
    .await;

    rt.update(|s, _| {
        s.drive_intent(DriveIntent::AskRename(at(ROADMAP)));
        s.drive.naming = TextEdit::new("Roadmap 2027");
        s.drive_intent(DriveIntent::SubmitName);
    });
    assert!(
        names(&rt.state).contains(&"Roadmap 2027".to_owned()),
        "drawn at once"
    );
    until(&mut rt, "the rename kept", |s| s.drive.optimism.is_empty()).await;
    assert!(
        rt.state.drive.notice.is_none(),
        "{:?}",
        rt.state.drive.notice
    );

    rt.update(|s, _| {
        s.drive_intent(DriveIntent::AskTrash(at(BUDGET)));
        s.drive_intent(DriveIntent::ConfirmTrash);
    });
    assert!(!names(&rt.state).contains(&"Budget".to_owned()));
    until(&mut rt, "the trash kept", |s| {
        s.drive.optimism.is_empty() && s.drive.trashed.is_some()
    })
    .await;
    rt.update(|s, _| s.drive_intent(DriveIntent::UndoTrash));
    until(&mut rt, "the document put back", |s| {
        s.drive.trashed.is_none() && names(s).contains(&"Budget".to_owned())
    })
    .await;
    assert!(
        rt.state.drive.notice.is_none(),
        "{:?}",
        rt.state.drive.notice
    );
    assert!(
        instance.unscripted_requests().is_empty(),
        "{:?}",
        instance.unscripted_requests()
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn a_folder_is_made_and_an_uploaded_file_is_opened_read_and_commented_on() {
    let instance = started().await;
    let mut rt = Box::pin(entered(&instance)).await;
    a_folder_is_made(&mut rt).await;
    a_file_is_uploaded(&mut rt, &instance).await;
    the_upload_is_read_and_commented_on(&mut rt).await;
    // Why: the client reads an outline with every document; the scripted
    // instance holds none for an imported file and says so.
    let stray: Vec<_> = instance
        .unscripted_requests()
        .into_iter()
        .filter(|request| request.query.as_deref() != Some("view=outline"))
        .collect();
    assert!(stray.is_empty(), "{stray:?}");
}

#[expect(
    clippy::future_not_send,
    reason = "the test drives its runtime on one thread"
)]
async fn a_folder_is_made(rt: &mut Runtime<PhoneState>) {
    rt.update(|s, _| {
        s.drive_intent(DriveIntent::AskNewFolder);
        s.drive.naming = TextEdit::new("Archive");
        s.drive_intent(DriveIntent::SubmitName);
    });
    until(rt, "the folder made", |s| {
        s.drive.optimism.is_empty() && names(s).contains(&"Archive".to_owned())
    })
    .await;
    assert!(
        rt.state.drive.notice.is_none(),
        "{:?}",
        rt.state.drive.notice
    );
}

#[expect(
    clippy::future_not_send,
    reason = "the test drives its runtime on one thread"
)]
async fn a_file_is_uploaded(rt: &mut Runtime<PhoneState>, instance: &ScriptedInstance) {
    rt.update(|s, _| {
        s.drive_intent(DriveIntent::Upload);
        s.file_picked(Some(PickedFile {
            name: "notes.md".to_owned(),
            mime: "text/markdown".to_owned(),
            bytes: b"# Notes\n\nHello from the phone.\n".to_vec(),
        }));
    });
    assert!(
        rt.state
            .drive
            .uploads
            .iter()
            .any(|upload| !upload.is_settled())
    );
    until(rt, "the upload answered", |s| {
        !s.drive.uploads.iter().any(|upload| !upload.is_settled())
    })
    .await;
    assert!(
        rt.state.drive.notice.is_none(),
        "{:?}",
        rt.state.drive.notice
    );
    until(rt, "the upload listed", |s| {
        names(s).contains(&"notes.md".to_owned())
    })
    .await;
    assert!(
        instance.unscripted_requests().is_empty(),
        "{:?}",
        instance.unscripted_requests()
    );
}

#[expect(
    clippy::future_not_send,
    reason = "the test drives its runtime on one thread"
)]
async fn the_upload_is_read_and_commented_on(rt: &mut Runtime<PhoneState>) {
    let uploaded = rt
        .state
        .drive
        .shown()
        .into_iter()
        .find(|entry| entry.name == "notes.md")
        .map(|entry| entry.id)
        .expect("the uploaded row");
    rt.update(move |s, _| s.drive_intent(DriveIntent::Open(uploaded)));
    until(rt, "the body read", |s| {
        s.drive.reader.as_ref().is_some_and(
            |reader| matches!(&reader.body, DriveBody::Markdown(text) if text.contains("Hello from the phone.")),
        )
    })
    .await;
    until(rt, "the document's facts read", |s| {
        s.drive
            .reader
            .as_ref()
            .is_some_and(|reader| reader.opened.is_some() && reader.comments.is_some())
    })
    .await;
    rt.update(|s, _| {
        s.drive_intent(DriveIntent::ShowComments);
        s.drive.commenting = TextEdit::new("Looks right");
        s.drive_intent(DriveIntent::SendComment);
    });
    until(rt, "the comment listed", |s| {
        s.drive.reader.as_ref().is_some_and(|reader| {
            !reader.sending && reader.comments.as_ref().is_some_and(|all| all.len() == 1)
        })
    })
    .await;
    assert!(
        rt.state.drive.commenting.text.is_empty(),
        "a posted comment clears its box"
    );
}
