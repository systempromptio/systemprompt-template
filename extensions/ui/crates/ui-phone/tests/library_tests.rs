// The documents and the preferences.

use systemprompt_ui_phone::components::theme::rune::TextEdit;
use systemprompt_ui_phone::model::{CommentLine, DocRow, ListPhase, ThemeWord};
use systemprompt_ui_phone::{Intent, Screen};
use systemprompt_ui_views::settings::{PUSH_KEY, SettingsSection};

use crate::support::{COMPACT, find, has, minutes_ago, run, settle, signed_in, tap, words};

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
    for page in ["account", "appearance", "notifications", "about"] {
        assert!(has(&rt, &format!("section-{page}")), "{page} is listed");
    }
    assert!(!has(&rt, "section-shortcuts"), "a phone has no keyboard");
    tap(&mut rt, "section-appearance");
    settle(&mut rt);
    assert_eq!(
        rt.state.routes.top(),
        &Screen::Setting(SettingsSection::Appearance)
    );
    tap(&mut rt, "scheme-2");
    rt.update(|s, _| {
        s.back();
    });
    settle(&mut rt);
    tap(&mut rt, "section-notifications");
    settle(&mut rt);
    tap(&mut rt, PUSH_KEY);
    rt.update(|s, _| {
        s.back();
    });
    settle(&mut rt);
    tap(&mut rt, "section-account");
    settle(&mut rt);
    assert!(
        has(&rt, "fact-address"),
        "the account page says where it is signed in"
    );
    tap(&mut rt, "sign-out");
    assert!(has(&rt, "sign-out-confirm"), "sign out asks once");
    assert!(!rt.state.sent.contains(&Intent::SignOut));
    let mut backed = false;
    rt.update(|s, _| backed = s.back());
    assert!(backed, "back puts the question away");
    settle(&mut rt);
    assert!(!has(&rt, "sign-out-confirm"));
    tap(&mut rt, "sign-out");
    tap(&mut rt, "sign-out");
    assert_eq!(
        rt.state.sent,
        vec![
            Intent::SetTheme(ThemeWord::Dark),
            Intent::SetNotifications(true),
            Intent::SignOut
        ]
    );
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
    assert_eq!(rt.state.folders.len(), 0);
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
    let drawn = rt.elements();
    let left = |words: &str| {
        drawn
            .iter()
            .find(|e| !e.exiting && e.text.as_deref() == Some(words))
            .map_or_else(|| panic!("no text {words}"), |e| e.rect[0])
    };
    assert!(
        (left("Resolve") - left("Looks good")).abs() < 0.5,
        "the action starts at the comment's own text edge"
    );
    assert!(has(&rt, "reopen-c2"), "a resolved comment offers Reopen");
    assert!(
        has(&rt, "resolve-c3"),
        "a settling comment keeps its action, in flight"
    );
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
