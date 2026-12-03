use std::sync::Arc;

use chrono::{TimeZone, Utc};
use systemprompt_identifiers::{
    DocumentCommentId, DocumentFolderId, DocumentId, DocumentRevisionId, UserId,
};
use systemprompt_models::documents::client::{
    DriveAccess, DriveComment, DriveComments, DriveDetail, DriveDocument, DriveFolder, DriveGrant,
    DriveListing, DriveRevision, DriveScope, InheritedFrom, ThumbnailSize,
};
use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_components::theme::rune::{Env, Runtime};
use systemprompt_ui_tour::probe::find;

use crate::entry::install_theme;
use crate::model::Admitted;
use crate::platform::MemoryPlatform;
use crate::route::Screen;
use crate::state::PhoneState;
use crate::state::library::{LibraryIntent, LibraryScope, Load, ReaderBody, scaled};

const COMPACT: (f32, f32) = (390.0, 844.0);
const HZ: f64 = 120.0;

fn document(id: &str, name: &str, mime: &str) -> DriveDocument {
    DriveDocument {
        id: DocumentId::new(id),
        folder_id: None,
        name: name.to_owned(),
        format: "markdown".to_owned(),
        mime_type: mime.to_owned(),
        head_revision_id: DocumentRevisionId::new("r1"),
        template_id: None,
        owner_user_id: UserId::new("u1"),
        created_at: "2026-11-01T09:00:00Z".to_owned(),
        updated_at: "2026-11-29T09:00:00Z".to_owned(),
        size_bytes: None,
        my_access: Some("edit".to_owned()),
    }
}

fn folder(id: &str, name: &str) -> DriveFolder {
    DriveFolder {
        id: DocumentFolderId::new(id),
        parent_id: None,
        name: name.to_owned(),
        owner_user_id: UserId::new("u1"),
        agent_edit_policy: None,
        created_at: "2026-11-01T09:00:00Z".to_owned(),
        updated_at: "2026-11-01T09:00:00Z".to_owned(),
    }
}

fn detail(doc: DriveDocument, access: &str) -> DriveDetail {
    DriveDetail {
        head: DriveRevision {
            id: doc.head_revision_id.clone(),
            document_id: doc.id.clone(),
            parent_revision_id: None,
            content_sha256: "0".repeat(64),
            author_user_id: UserId::new("u1"),
            actor_kind: "user".to_owned(),
            origin_kind: "ui".to_owned(),
            message: None,
            created_at: doc.created_at.clone(),
        },
        document: doc,
        my_access: access.to_owned(),
        folder_path: Some("/Plans".to_owned()),
    }
}

fn comment(id: &str, parent: Option<&str>, who: &str, body: &str) -> DriveComment {
    DriveComment {
        id: DocumentCommentId::new(id),
        anchor: None,
        author_user_id: UserId::new("u2"),
        author_name: Some(who.to_owned()),
        body: body.to_owned(),
        parent_id: parent.map(DocumentCommentId::new),
        created_at: "2026-11-29T09:00:00Z".to_owned(),
        resolved_at: None,
        resolved_by: None,
    }
}

fn phone() -> PhoneState {
    install_theme();
    let now = Utc
        .with_ymd_and_hms(2026, 11, 30, 9, 0, 0)
        .single()
        .expect("an instant");
    let mut state = PhoneState::offline(COMPACT, Arc::new(MemoryPlatform::default())).at(now);
    state.admitted = Admitted::ALL;
    state.routes.reset(Screen::Library);
    state
}

fn run(state: PhoneState) -> Runtime<PhoneState> {
    let mut rt = Runtime::new(state, crate::view::view, COMPACT, Env::new(false, 2.0));
    rt.frame(0.0);
    rt
}

fn settle(rt: &mut Runtime<PhoneState>) {
    rt.invalidate();
    for _ in 0..(2.0 * HZ) as usize {
        rt.frame(1.0 / HZ);
    }
}

fn tap(rt: &mut Runtime<PhoneState>, key: &str) {
    let (x, y) = rt
        .find(key)
        .unwrap_or_else(|| panic!("no element keyed {key}"));
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    rt.frame(1.0 / HZ);
}

fn words(rt: &Runtime<PhoneState>) -> String {
    rt.elements()
        .into_iter()
        .filter(|e| !e.exiting)
        .flat_map(|e| [e.text, e.label])
        .flatten()
        .collect::<Vec<_>>()
        .join(" | ")
}

fn listed(state: &mut PhoneState) {
    state.library_listed(
        DriveListing {
            folders: vec![folder("f1", "Plans")],
            documents: vec![
                document("d1", "Roadmap", "text/markdown"),
                document("d2", "Logo", "image/png"),
            ],
            next_cursor: Some("c2".to_owned()),
        },
        false,
    );
}

#[test]
fn the_list_draws_folders_and_documents_and_asks_for_pictures() {
    let mut state = phone();
    listed(&mut state);
    assert_eq!(
        state.library.outbox,
        vec![
            LibraryIntent::Thumbnail {
                id: DocumentId::new("d1"),
                size: ThumbnailSize::Small
            },
            LibraryIntent::Thumbnail {
                id: DocumentId::new("d2"),
                size: ThumbnailSize::Small
            },
        ]
    );
    let rgba = vec![0u8; 128 * 64 * 4];
    state.library_thumbnail(&DocumentId::new("d2"), Some((128, 64, rgba)));
    state.library_thumbnail(&DocumentId::new("d1"), None);
    assert!(state.library.documents[1].1.image.is_some());
    assert!(state.library.documents[0].1.answered && state.library.documents[0].1.image.is_none());
    let rt = run(state);
    let all = words(&rt);
    assert!(
        all.contains("Roadmap") && all.contains("Plans") && all.contains("Picture of Logo"),
        "{all}"
    );
    assert!(all.contains("Updated"), "{all}");
    assert!(rt.find("library-more").is_some());
}

#[test]
fn a_scope_and_a_folder_list_again() {
    let mut state = phone();
    state.library.chat = Some(
        systemprompt_identifiers::ContextId::try_new("6f1c2d3e-4a5b-4c6d-8e9f-0a1b2c3d4e5f")
            .expect("a context id"),
    );
    listed(&mut state);
    state.library.outbox.clear();
    state.library_scope(1);
    state.library_folder(folder("f1", "Plans"));
    state.library_folder_up();
    state.library_scope(3);
    let scopes: Vec<_> = state
        .library
        .outbox
        .iter()
        .filter_map(|i| match i {
            LibraryIntent::List { scope, folder, .. } => Some((scope.clone(), folder.clone())),
            _ => None,
        })
        .collect();
    assert_eq!(scopes[0], (DriveScope::Mine, None));
    assert_eq!(
        scopes[1],
        (DriveScope::Mine, Some(DocumentFolderId::new("f1")))
    );
    assert_eq!(scopes[2], (DriveScope::Mine, None));
    assert!(matches!(scopes[3].0, DriveScope::Context(_)));
    assert!(matches!(state.library.scope, LibraryScope::Chat(_)));
}

#[test]
fn search_empty_and_failed_say_so_in_each_language() {
    let mut state = phone();
    state.library.query.text = "zebra".to_owned();
    state.library_listed(
        DriveListing {
            folders: vec![],
            documents: vec![],
            next_cursor: None,
        },
        false,
    );
    state.locale = Locale::Fr;
    let rt = run(state);
    assert!(words(&rt).contains("Aucun nom de document ne correspond à « zebra »"));
    let mut state = phone();
    state.library_list_failed("offline".to_owned());
    state.locale = Locale::Nl;
    let mut rt = run(state);
    assert!(words(&rt).contains("De Drive kon niet worden gelezen."));
    rt.state.library.outbox.clear();
    tap(&mut rt, "library-refresh");
    assert!(matches!(
        rt.state.library.outbox.first(),
        Some(LibraryIntent::List { cursor: None, .. })
    ));
}

#[test]
fn upload_is_an_intent_and_more_sends_the_cursor() {
    let mut state = phone();
    listed(&mut state);
    state.library.outbox.clear();
    let mut rt = run(state);
    tap(&mut rt, "library-upload");
    tap(&mut rt, "library-more");
    assert_eq!(
        rt.state.library.outbox[0],
        LibraryIntent::Upload { folder: None }
    );
    assert!(
        matches!(&rt.state.library.outbox[1], LibraryIntent::List { cursor: Some(c), .. } if c == "c2")
    );
}

#[test]
fn a_document_opens_reads_and_replies() {
    let mut state = phone();
    listed(&mut state);
    let mut rt = run(state);
    tap(&mut rt, "library-doc-d1");
    settle(&mut rt);
    assert_eq!(
        rt.state.routes.top(),
        &Screen::LibraryDocument(DocumentId::new("d1"))
    );
    assert!(
        rt.state
            .library
            .outbox
            .contains(&LibraryIntent::Open(DocumentId::new("d1")))
    );
    let doc = document("d1", "Roadmap", "text/markdown");
    rt.state.library_opened(
        detail(doc, "edit"),
        ReaderBody::Text(vec!["First line.".to_owned()]),
    );
    rt.state.library_comments(DriveComments {
        comments: vec![
            comment("c1", None, "Bea", "Looks good"),
            comment("c2", Some("c1"), "Ada", "Thanks"),
        ],
    });
    settle(&mut rt);
    assert!(words(&rt).contains("First line."));
    tap(&mut rt, "reader-panes");
    rt.state.library_pane(1);
    settle(&mut rt);
    let all = words(&rt);
    assert!(
        all.contains("Bea wrote: Looks good") && all.contains("Ada wrote: Thanks"),
        "{all}"
    );
    tap(&mut rt, "reply-c1");
    assert_eq!(
        rt.state.library.reader.replying_to,
        Some(DocumentCommentId::new("c1"))
    );
    rt.state.library.reader.reply.text = "On it".to_owned();
    settle(&mut rt);
    tap(&mut rt, "send-reply");
    assert!(rt.state.library.outbox.contains(&LibraryIntent::Reply {
        id: DocumentId::new("d1"),
        parent: Some(DocumentCommentId::new("c1")),
        body: "On it".to_owned(),
    }));
    rt.state.library_replied(Some("refused".to_owned()));
    assert_eq!(rt.state.library.reader.reply.text, "On it");
    rt.state.library_replied(None);
    assert_eq!(rt.state.library.reader.reply.text, "");
}

#[test]
fn a_pdf_turns_pages_and_takes_no_comments() {
    let mut state = phone();
    state.library_open(DocumentId::new("p1"), "application/pdf");
    if let ReaderBody::Pdf { pages, .. } = &mut state.library.reader.body {
        *pages = 3;
    }
    let doc = document("p1", "Deck", "application/pdf");
    let mut rt = run(state);
    rt.state.library_opened(
        detail(doc, "edit"),
        ReaderBody::Pdf {
            pages: 3,
            page: 0,
            shown: None,
        },
    );
    settle(&mut rt);
    assert!(words(&rt).contains("1 / 3"));
    rt.state.library.outbox.clear();
    tap(&mut rt, "pdf-next");
    assert_eq!(
        rt.state.library.outbox,
        vec![LibraryIntent::Page {
            id: DocumentId::new("p1"),
            page: 1
        }]
    );
    rt.state
        .library_page(1, scaled(2, 2, &[0; 16], ThumbnailSize::Large));
    settle(&mut rt);
    assert!(rt.find("pdf-page").is_some());
    rt.state.library_pane(1);
    rt.state
        .library_comments(DriveComments { comments: vec![] });
    settle(&mut rt);
    assert!(words(&rt).contains("A PDF does not take comments."));
    assert!(rt.find("send-reply").is_none());
}

#[test]
fn the_share_pane_reads_access_and_copies_the_link() {
    let mut state = phone();
    state.library_open(DocumentId::new("d1"), "text/markdown");
    state.library_pane(2);
    assert!(
        state
            .library
            .outbox
            .contains(&LibraryIntent::Share(DocumentId::new("d1")))
    );
    assert_eq!(state.library.reader.share_load, Load::Loading);
    state.library.reader.share_load = Load::Ready;
    state.library.reader.access = Some(DriveAccess {
        document_id: DocumentId::new("d1"),
        owner: "Ada".to_owned(),
        my_access: "view".to_owned(),
        grants: vec![DriveGrant {
            grant_id: "g1".to_owned(),
            subject_kind: "user".to_owned(),
            subject_value: "bea@example.com".to_owned(),
            display_name: Some("Bea".to_owned()),
            level: "comment".to_owned(),
            granted_by: "Ada".to_owned(),
            granted_at: "2026-11-01T09:00:00Z".to_owned(),
            folder_id: None,
            inherited_from: Some(InheritedFrom {
                folder_id: DocumentFolderId::new("f1"),
                name: "Plans".to_owned(),
            }),
        }],
        inherited: vec![],
        agent_cap: None,
    });
    state.locale = Locale::Es;
    let mut rt = run(state);
    settle(&mut rt);
    let all = words(&rt);
    assert!(
        all.contains("Bea, Comentar, Desde Plans") && all.contains("Propietario"),
        "{all}"
    );
    tap(&mut rt, "copy-link");
    assert!(
        rt.state
            .library
            .outbox
            .contains(&LibraryIntent::CopyLink(DocumentId::new("d1")))
    );
    rt.state.library.reader.copied = true;
    settle(&mut rt);
    assert!(words(&rt).contains("Enlace interno copiado"));
    assert!(find(&rt, "copy-link").rect[3] > 0.0);
}

#[test]
fn a_picture_is_scaled_to_the_size_and_a_bad_one_refused() {
    let big = vec![7u8; 1024 * 512 * 4];
    let small = scaled(1024, 512, &big, ThumbnailSize::Small).expect("scaled");
    assert_eq!(small.size(), (64, 32));
    assert!(scaled(10, 10, &[0; 3], ThumbnailSize::Small).is_none());
    assert!(scaled(0, 10, &[], ThumbnailSize::Small).is_none());
}
