// The open document's threads: a comment pinned to a place, a reply, a
// settle put back on refusal, the filter, a body the host draws, presence.

use systemprompt_ui_sections::drive::model::{CommentFilter, DocKind};
use systemprompt_ui_sections::drive::{
    DriveAnswer, DriveAsked, DriveBody, DriveIntent, DriveNoticeTitle, DrivePage, DriveProblem,
    DriveRequest, open_document,
};

use super::reader::{comment, reading};
use super::{Fake, at};

fn reply(id: &str, parent: &str) -> systemprompt_ui_sections::drive::model::Comment {
    let mut held = comment(id, false);
    held.parent = Some(at(parent));
    held.reply = true;
    held
}

#[test]
fn a_comment_is_pinned_where_the_person_asked() {
    let mut fake = reading();
    fake.press(DriveIntent::CommentOn(Some("node-3".to_owned())));
    fake.state.commenting.text = "Tighten this".to_owned();
    let asked = fake.press(DriveIntent::SendComment);
    assert_eq!(
        asked,
        [DriveRequest::Comment {
            id: at("notes"),
            body: "Tighten this".to_owned(),
            anchor: Some("node-3".to_owned()),
        }]
    );
    assert_eq!(fake.state.reader.and_then(|r| r.anchor), None);
}

#[test]
fn a_reply_goes_to_its_thread_and_clears_when_heard() {
    let mut fake = reading();
    fake.press(DriveIntent::ReplyTo(at("c1")));
    assert_eq!(fake.press(DriveIntent::SendReply), Vec::new());
    fake.state.replying.text = " Agreed ".to_owned();
    let asked = fake.press(DriveIntent::SendReply);
    assert_eq!(
        asked,
        [DriveRequest::Reply {
            id: at("notes"),
            parent: at("c1"),
            body: "Agreed".to_owned(),
        }]
    );
    assert_eq!(fake.press(DriveIntent::SendReply), Vec::new());
    let asked = fake.hear(DriveAnswer::Replied);
    assert_eq!(asked, [DriveRequest::Open(at("notes"))]);
    let reader = fake.state.reader.as_ref().expect("a reader");
    assert!(reader.replying.is_none() && !reader.answering);
    assert_eq!(fake.state.replying.text, "");
}

#[test]
fn a_refused_reply_keeps_what_was_typed() {
    let mut fake = reading();
    fake.press(DriveIntent::ReplyTo(at("c1")));
    fake.state.replying.text = "Agreed".to_owned();
    fake.press(DriveIntent::SendReply);
    fake.hear(DriveAnswer::Refused {
        asked: DriveAsked::Reply,
        problem: DriveProblem::Unreachable,
    });
    let reader = fake.state.reader.as_ref().expect("a reader");
    assert_eq!(reader.replying, Some(at("c1")));
    assert!(!reader.answering);
    assert_eq!(fake.state.replying.text, "Agreed");
    assert_eq!(
        fake.state.notice.map(|n| n.title),
        Some(DriveNoticeTitle::Commented)
    );
}

#[test]
fn cancel_leaves_the_thread_unanswered() {
    let mut fake = reading();
    fake.press(DriveIntent::ReplyTo(at("c1")));
    fake.state.replying.text = "draft".to_owned();
    fake.press(DriveIntent::CancelReply);
    assert!(
        fake.state
            .reader
            .as_ref()
            .is_some_and(|r| r.replying.is_none())
    );
    assert_eq!(fake.state.replying.text, "");
}

#[test]
fn a_refused_settle_puts_the_thread_back() {
    let mut fake = reading();
    fake.press(DriveIntent::SettleComment(at("c1")));
    let resolved = |fake: &Fake| {
        fake.state
            .reader
            .as_ref()
            .and_then(|r| r.comments.as_ref())
            .and_then(|all| all.iter().find(|c| c.id == at("c1")).map(|c| c.resolved))
    };
    assert_eq!(resolved(&fake), Some(true));
    let asked = fake.hear(DriveAnswer::Refused {
        asked: DriveAsked::Settle,
        problem: DriveProblem::Unreachable,
    });
    assert_eq!(asked, Vec::new());
    assert_eq!(resolved(&fake), Some(false));
    assert!(
        fake.state
            .reader
            .as_ref()
            .is_some_and(|r| r.settling.is_empty())
    );
}

#[test]
fn the_filter_lists_open_or_resolved_threads_with_their_replies() {
    let mut fake = reading();
    fake.hear(DriveAnswer::Comments {
        id: at("notes"),
        comments: vec![comment("c1", false), reply("r1", "c1"), comment("c2", true)],
    });
    let reader = fake.state.reader.clone().expect("a reader");
    let ids: Vec<_> = reader.threads().iter().map(|c| c.id.clone()).collect();
    assert_eq!(ids, [at("c1")]);
    assert_eq!(reader.replies_to(&at("c1")).len(), 1);
    assert_eq!(reader.open_comments(), 1);
    fake.press(DriveIntent::FilterComments(CommentFilter::Resolved));
    let reader = fake.state.reader.clone().expect("a reader");
    let ids: Vec<_> = reader.threads().iter().map(|c| c.id.clone()).collect();
    assert_eq!(ids, [at("c2")]);
}

#[test]
fn a_body_the_host_draws_still_frames_the_open_document() {
    let mut fake = Fake::read();
    let asked = {
        open_document(
            &mut fake,
            at("grid"),
            "Budget.xlsx".to_owned(),
            DocKind::Sheet,
        );
        std::mem::take(&mut fake.asked)
    };
    assert_eq!(asked.first(), Some(&DriveRequest::Open(at("grid"))));
    assert_eq!(fake.state.page, DrivePage::Document(at("grid")));
    fake.hear(DriveAnswer::Body {
        id: at("grid"),
        body: DriveBody::Desk(DocKind::Sheet),
    });
    let reader = fake.state.reader.as_ref().expect("a reader");
    assert_eq!(reader.body, DriveBody::Desk(DocKind::Sheet));
    assert_eq!(reader.name, "Budget.xlsx");
    open_document(
        &mut fake,
        at("grid"),
        "Budget.xlsx".to_owned(),
        DocKind::Sheet,
    );
    assert_eq!(fake.asked, Vec::new());
}

#[test]
fn presence_names_who_else_has_the_document_open() {
    let mut fake = reading();
    fake.hear(DriveAnswer::Presence {
        id: at("brief"),
        editors: vec!["Cy".to_owned()],
    });
    assert!(
        fake.state
            .reader
            .as_ref()
            .is_some_and(|r| r.editors.is_empty())
    );
    fake.hear(DriveAnswer::Presence {
        id: at("notes"),
        editors: vec!["Cy".to_owned(), "Di".to_owned()],
    });
    assert_eq!(
        fake.state.reader.map(|r| r.editors),
        Some(vec!["Cy".to_owned(), "Di".to_owned()])
    );
}
