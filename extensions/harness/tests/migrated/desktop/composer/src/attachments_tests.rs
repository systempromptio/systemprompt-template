//! Attachments and drafts the composer holds.

use std::path::Path;

use systemprompt_engine::store::SessionId;
use systemprompt_harness_views::composer::drafts::{Attachment, Draft, Drafts, add};

#[test]
fn an_identical_attachment_is_added_once() {
    let mut list = Vec::new();
    let report = Attachment::file(Path::new("/work/notes/plan.md"));
    assert!(add(&mut list, [report.clone(), report.clone()]));
    assert!(!add(&mut list, [report]));
    assert_eq!(list.len(), 1);
}

#[test]
fn a_file_attachment_is_labelled_by_its_file_name() {
    let attachment = Attachment::file(Path::new("/work/images/diagram.png"));
    assert_eq!(attachment.label, "diagram.png");
}

#[test]
fn each_session_keeps_its_own_draft_until_it_is_taken() {
    let mut drafts = Drafts::default();
    let first = SessionId::mint(&crate::IDS);
    let second = SessionId::mint(&crate::IDS);
    let draft = |text: &str| Draft {
        text: text.to_owned(),
        attachments: Vec::new(),
    };
    drafts.keep(Some(first.clone()), draft("first"));
    drafts.keep(Some(second.clone()), draft("second"));
    drafts.keep(None, draft("new session"));
    assert_eq!(drafts.take(Some(&second)).text, "second");
    assert_eq!(drafts.take(Some(&first)).text, "first");
    assert_eq!(drafts.take(None).text, "new session");
    assert!(drafts.take(Some(&first)).is_empty());
}

#[test]
fn a_blank_draft_replaces_and_clears_the_kept_one() {
    let mut drafts = Drafts::default();
    let session = SessionId::mint(&crate::IDS);
    drafts.keep(
        Some(session.clone()),
        Draft {
            text: "half written".to_owned(),
            attachments: Vec::new(),
        },
    );
    drafts.keep(
        Some(session.clone()),
        Draft {
            text: "   ".to_owned(),
            attachments: Vec::new(),
        },
    );
    assert!(drafts.take(Some(&session)).is_empty());
}
