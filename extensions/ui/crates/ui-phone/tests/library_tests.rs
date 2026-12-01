// The inbox, the documents and the preferences.

use systemprompt_ui_phone::components::theme::rune::TextEdit;
use systemprompt_ui_phone::model::{
    CommentLine, DocRow, InboxRow, ListPhase, PushRegistration, ThemeWord,
};
use systemprompt_ui_phone::{Effect, Intent, PushPermission, Screen};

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
fn the_inbox_asks_for_notifications_and_shows_where_they_stand() {
    let (mut state, platform) = signed_in(COMPACT);
    state.routes.reset(Screen::Inbox);
    state.inbox.phase = ListPhase::Empty;
    let mut rt = run(state, COMPACT, false);
    assert!(!has(&rt, "push-ask"), "no line before the device says");
    rt.update(|s, _| s.push_permission(PushPermission::NotAsked));
    rt.frame(1.0 / 60.0);
    tap(&mut rt, "action");
    assert!(
        platform
            .effects()
            .contains(&Effect::PushPermissionRequested)
    );
    rt.update(|s, _| s.push_permission(PushPermission::Denied));
    rt.frame(1.0 / 60.0);
    tap(&mut rt, "action");
    assert!(
        platform
            .effects()
            .contains(&Effect::NotificationSettingsOpened)
    );
    rt.update(|s, _| {
        s.push_permission(PushPermission::Granted);
        s.inbox.push = PushRegistration::Failed {
            cause: "The instance could not be reached.".to_owned(),
        };
    });
    rt.frame(1.0 / 60.0);
    assert!(platform.effects().contains(&Effect::PushTokenRequested));
    assert!(has(&rt, "push-failed"));
    rt.update(|s, _| s.inbox.push = PushRegistration::Registered);
    rt.frame(1.0 / 60.0);
    assert!(has(&rt, "push-registered"));
}

#[test]
fn a_row_being_marked_says_so() {
    let (mut state, _) = signed_in(COMPACT);
    state.routes.reset(Screen::Inbox);
    state.inbox.phase = ListPhase::Content;
    state.inbox.rows = vec![InboxRow {
        id: "n1".to_owned(),
        title: "Run finished".to_owned(),
        body: "Fix the build finished".to_owned(),
        at: minutes_ago(3),
        unread: true,
    }];
    state.inbox.marking = vec!["n1".to_owned()];
    let rt = run(state, COMPACT, false);
    assert!(has(&rt, "marking") && !has(&rt, "new"));
}

#[test]
fn folders_open_and_go_back_and_more_documents_follow() {
    let (mut state, _) = signed_in(COMPACT);
    state.routes.reset(Screen::Documents);
    state.documents.phase = ListPhase::Content;
    state.documents.more = true;
    state.documents.rows = vec![DocRow {
        id: "f1".to_owned(),
        name: "Plans".to_owned(),
        folder: true,
        updated_at: None,
    }];
    let mut rt = run(state, COMPACT, false);
    tap(&mut rt, "doc-f1");
    tap(&mut rt, "more-documents");
    assert!(has(&rt, "folder-up"));
    assert!(words(&rt).contains("Plans"));
    tap(&mut rt, "folder-up");
    assert_eq!(
        rt.state.sent,
        vec![
            Intent::OpenFolder(Some("f1".to_owned())),
            Intent::MoreDocuments,
            Intent::OpenFolder(None)
        ]
    );
    assert!(rt.state.folders.is_empty());
}

#[test]
fn a_document_shows_its_body_and_settles_its_comments() {
    let (mut state, _) = signed_in(COMPACT);
    state.routes.reset(Screen::Documents);
    state.routes.push(Screen::Document("d1".to_owned()));
    state.document.id = "d1".to_owned();
    state.document.phase = ListPhase::Content;
    state.document.body = vec!["First paragraph.".to_owned(), "Second.".to_owned()];
    let comment = |id: &str, resolved: bool| CommentLine {
        id: id.to_owned(),
        author: "ada".to_owned(),
        body: "Looks good".to_owned(),
        at: Some(minutes_ago(5)),
        resolved,
    };
    state.document.comments = vec![
        comment("c1", false),
        comment("c2", true),
        comment("c3", false),
    ];
    state.document.settling = vec!["c3".to_owned()];
    let mut rt = run(state, COMPACT, false);
    assert!(has(&rt, "doc-body") && words(&rt).contains("First paragraph."));
    tap(&mut rt, "resolve-c1");
    tap(&mut rt, "reopen-c2");
    tap(&mut rt, "resolve-c3");
    assert_eq!(
        rt.state.sent,
        vec![
            Intent::ResolveComment("c1".to_owned()),
            Intent::ReopenComment("c2".to_owned())
        ]
    );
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
