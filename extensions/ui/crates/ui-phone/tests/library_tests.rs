// The inbox, the documents and the preferences.

use systemprompt_ui_phone::components::theme::rune::TextEdit;
use systemprompt_ui_phone::model::{CommentLine, DocRow, InboxRow, ListPhase, ThemeWord};
use systemprompt_ui_phone::{Intent, Screen};

use crate::support::{COMPACT, find, has, minutes_ago, run, settle, signed_in, tap, words};

#[test]
fn the_inbox_marks_unread_and_reads_them() {
    let (mut state, _) = signed_in(COMPACT);
    state.routes.reset(Screen::Inbox);
    state.inbox.phase = ListPhase::Content;
    state.inbox.unread = 1;
    state.inbox.rows = vec![InboxRow {
        id: "n1".to_owned(),
        title: "Run finished".to_owned(),
        body: "Fix the build finished".to_owned(),
        at: minutes_ago(3),
        unread: true,
    }];
    let mut rt = run(state, COMPACT, false);
    let label = find(&rt, "note-n1").label.unwrap_or_default();
    assert!(
        label.contains("unread") && label.contains("08:57 UTC"),
        "{label}"
    );
    assert!(words(&rt).contains("New"));
    tap(&mut rt, "note-n1");
    tap(&mut rt, "mark-all-read");
    assert_eq!(
        rt.state.sent,
        vec![Intent::MarkRead("n1".to_owned()), Intent::MarkAllRead]
    );
}

#[test]
fn an_empty_inbox_says_so() {
    let (mut state, _) = signed_in(COMPACT);
    state.routes.reset(Screen::Inbox);
    state.inbox.phase = ListPhase::Empty;
    let rt = run(state, COMPACT, false);
    assert!(words(&rt).contains("You are all caught up"));
}

#[test]
fn a_document_opens_and_a_refused_comment_keeps_its_draft() {
    let (mut state, _) = signed_in(COMPACT);
    state.routes.reset(Screen::Documents);
    state.documents.phase = ListPhase::Content;
    state.documents.rows = vec![
        DocRow {
            id: "f1".to_owned(),
            name: "Plans".to_owned(),
            folder: true,
            updated_at: None,
        },
        DocRow {
            id: "d1".to_owned(),
            name: "Roadmap".to_owned(),
            folder: false,
            updated_at: Some(minutes_ago(60)),
        },
    ];
    let mut rt = run(state, COMPACT, false);
    let folder = find(&rt, "doc-f1");
    assert_eq!(folder.role, "button", "a folder opens like a document");
    tap(&mut rt, "doc-f1");
    assert!(
        rt.state
            .sent
            .contains(&Intent::OpenFolder(Some("f1".to_owned())))
    );
    tap(&mut rt, "doc-d1");
    settle(&mut rt);
    assert_eq!(rt.state.routes.top(), &Screen::Document("d1".to_owned()));
    assert!(
        rt.state
            .sent
            .contains(&Intent::OpenDocument("d1".to_owned()))
    );
    rt.update(|s, _| {
        s.document.id = "d1".to_owned();
        s.document.name = "Roadmap".to_owned();
        s.document.phase = ListPhase::Content;
        s.document.comments = vec![CommentLine {
            id: "c1".to_owned(),
            author: "ada".to_owned(),
            body: "Looks good".to_owned(),
            at: Some(minutes_ago(5)),
            resolved: false,
        }];
        s.comment = TextEdit::new("Ship it");
        s.document.fault = Some("A limit of the instance refused this.".to_owned());
    });
    rt.frame(1.0 / 60.0);
    assert!(has(&rt, "comment-c1"));
    assert_eq!(find(&rt, "comment-refused").role, "alert");
    assert_eq!(rt.state.comment.text, "Ship it");
    tap(&mut rt, "post-comment");
    assert!(
        rt.state
            .sent
            .contains(&Intent::Comment("Ship it".to_owned()))
    );
}

#[test]
fn preferences_choose_a_scheme_and_sign_out() {
    let (mut state, _) = signed_in(COMPACT);
    state.routes.reset(Screen::Preferences);
    state.preferences.phase = ListPhase::Content;
    state.preferences.instance = "acme.example".to_owned();
    state.preferences.version = "0.87.0".to_owned();
    let mut rt = run(state, COMPACT, false);
    tap(&mut rt, "theme-dark");
    tap(&mut rt, "notifications");
    tap(&mut rt, "sign-out");
    assert_eq!(
        rt.state.sent,
        vec![
            Intent::SetTheme(ThemeWord::Dark),
            Intent::SetNotifications(true),
            Intent::SignOut
        ]
    );
    assert!(words(&rt).contains("Instance: acme.example"));
}

#[test]
fn inside_a_folder_a_row_leads_back_to_all_documents() {
    let (mut state, _) = signed_in(COMPACT);
    state.routes.reset(Screen::Documents);
    state.documents.phase = ListPhase::Content;
    state.documents.folder = Some("f1".to_owned());
    state.documents.rows = vec![DocRow {
        id: "d2".to_owned(),
        name: "Q3 plan".to_owned(),
        folder: false,
        updated_at: None,
    }];
    let mut rt = run(state, COMPACT, false);
    tap(&mut rt, "documents-top");
    assert_eq!(rt.state.sent, vec![Intent::OpenFolder(None)]);
}

#[test]
fn mark_all_as_read_is_the_trailing_action_of_the_unread_header() {
    let (mut state, _) = signed_in(COMPACT);
    state.routes.reset(Screen::Inbox);
    state.inbox.phase = ListPhase::Content;
    state.inbox.unread = 2;
    state.inbox.rows = vec![InboxRow {
        id: "n1".to_owned(),
        title: "Run finished".to_owned(),
        body: "Fix the build finished".to_owned(),
        at: minutes_ago(3),
        unread: true,
    }];
    let rt = run(state, COMPACT, false);
    let header = find(&rt, "inbox-header").rect;
    let heading = find(&rt, "unread-heading");
    let action = find(&rt, "mark-all-read").rect;
    assert_eq!(heading.text.as_deref(), Some("2 unread"));
    assert!(
        (action[0] + action[2] - (header[0] + header[2])).abs() < 0.5,
        "the action ends at the header's trailing edge: {action:?} in {header:?}"
    );
    assert!(heading.rect[0] < action[0], "the count leads");
    assert!(
        (heading.rect[0] - header[0]).abs() < 0.5,
        "the count is leading-aligned"
    );
}
