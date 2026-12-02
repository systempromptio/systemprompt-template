// The phone Library against core's scripted instance: the list, a search, a
// document opened and read, a reply taken, and a refresh that fails putting
// the rows already shown back, all through the shell's presses and the live
// client, with no unscripted request.

use systemprompt_identifiers::{
    DocumentCommentId, DocumentFolderId, DocumentId, DocumentRevisionId, UserId,
};
use systemprompt_models::documents::client::{
    DriveComment, DriveDetail, DriveDocument, DriveFolder, DriveOutline, DriveRevision,
};
use systemprompt_scripted_instance::{DocumentScript, ScriptedInstance};
use systemprompt_ui_phone::components::theme::rune::{Runtime, TextEdit};
use systemprompt_ui_phone::state::library::{Load, ReaderBody};
use systemprompt_ui_phone::{Destination, MemoryPlatform, PhoneState};

use crate::flows::{phone, sign_in, until};
use crate::support::tap;

const ROADMAP: &str = "00000000-0000-4000-8000-0000000000d1";
const BUDGET: &str = "00000000-0000-4000-8000-0000000000d2";
const PLANS: &str = "00000000-0000-4000-8000-0000000000f1";
const AT: &str = "2026-11-29T09:00:00Z";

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
            my_access: Some("edit".to_owned()),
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
        my_access: "edit".to_owned(),
        folder_path: None,
    }
}

fn instance_builder() -> systemprompt_scripted_instance::ScriptedInstanceBuilder {
    let roadmap = DocumentScript::new(detail(ROADMAP, "Roadmap", 1))
        .outline(DriveOutline {
            revision_id: revision(1),
            format: "markdown".to_owned(),
            lines: vec![
                "n1:0a1b2c3d| # Plan".to_owned(),
                "n2:4e5f6a7b| First, the docs.".to_owned(),
            ],
        })
        .comment(DriveComment {
            id: DocumentCommentId::try_new("00000000-0000-4000-8000-0000000000c1")
                .expect("a comment id"),
            anchor: None,
            author_user_id: UserId::new("u2"),
            author_name: Some("Bea".to_owned()),
            body: "Looks right".to_owned(),
            parent_id: None,
            created_at: AT.to_owned(),
            resolved_at: None,
            resolved_by: None,
        });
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
        .phone_document(roadmap)
        .phone_document(DocumentScript::new(detail(BUDGET, "Budget", 2)))
}

// Why: a page or a row slides in; a tap lands only once it has come to rest.
fn rest(rt: &mut Runtime<PhoneState>) {
    for _ in 0..120 {
        rt.frame(1.0 / 60.0);
    }
}

#[expect(
    clippy::future_not_send,
    reason = "the test drives its runtime on one thread"
)]
async fn library(
    instance: &ScriptedInstance,
) -> (Runtime<PhoneState>, std::sync::Arc<MemoryPlatform>) {
    let (mut rt, platform) = phone(instance);
    sign_in(&mut rt, &platform, instance).await;
    rt.update(|s, _| s.go(Destination::Documents));
    rt.frame(1.0 / 60.0);
    tap(&mut rt, "open-library");
    until(&mut rt, "the Library listed", |s| {
        s.library.load == Load::Ready && s.library.documents.len() == 2
    })
    .await;
    rest(&mut rt);
    (rt, platform)
}

#[tokio::test(flavor = "multi_thread")]
async fn the_library_lists_searches_opens_reads_and_replies() {
    let instance = instance_builder()
        .start()
        .await
        .expect("the instance starts");
    let (mut rt, _platform) = Box::pin(library(&instance)).await;
    assert_eq!(rt.state.library.folders.len(), 1);
    assert!(rt.find("upload-not-offered").is_some());
    assert!(
        rt.state
            .library
            .documents
            .iter()
            .all(|(_, thumb)| thumb.answered || thumb.image.is_none())
    );
    rt.update(|s, _| s.library.query = TextEdit::new("road"));
    tap(&mut rt, "library-refresh");
    until(&mut rt, "the search answered", |s| {
        s.library.load == Load::Ready && s.library.documents.len() == 1
    })
    .await;
    rest(&mut rt);
    tap(&mut rt, &format!("library-doc-{ROADMAP}"));
    until(&mut rt, "the document read", |s| {
        matches!(&s.library.reader.body, ReaderBody::Text(lines) if lines.iter().any(|l| l == "First, the docs."))
            && s.library.reader.comments.comments.len() == 1
    })
    .await;
    rest(&mut rt);
    // Why: the middle of the three panes is the comments.
    tap(&mut rt, "reader-panes");
    rest(&mut rt);
    rt.update(|s, _| s.library.reader.reply = TextEdit::new("Agreed"));
    tap(&mut rt, "send-reply");
    until(&mut rt, "the reply taken", |s| {
        !s.library.reader.sending && s.library.reader.reply.text.is_empty()
    })
    .await;
    until(&mut rt, "the reply listed", |s| {
        s.library.reader.comments.comments.len() == 2
    })
    .await;
    assert_eq!(instance.document_comments(ROADMAP).len(), 2);
    assert!(
        instance.unscripted_requests().is_empty(),
        "{:?}",
        instance.unscripted_requests()
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn a_refresh_that_fails_puts_the_rows_back() {
    let instance = instance_builder()
        .start()
        .await
        .expect("the instance starts");
    let (mut rt, _platform) = Box::pin(library(&instance)).await;
    assert!(rt.state.notice.is_none());
    instance.shutdown().await.expect("the instance stops");
    tap(&mut rt, "library-refresh");
    assert_eq!(rt.state.library.load, Load::Loading);
    until(&mut rt, "the rows put back", |s| {
        s.library.load == Load::Ready && s.notice.is_some()
    })
    .await;
    assert_eq!(rt.state.library.documents.len(), 2);
}
