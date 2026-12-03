// The documents and the preferences.

use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_phone::components::theme::rune::TextEdit;
use systemprompt_ui_phone::model::{CommentLine, DocRow, ListPhase, ThemeWord};
use systemprompt_ui_phone::state::settings::{KeptLook, LOOK_KEY};
use systemprompt_ui_phone::view::SHEET_KEY;
use systemprompt_ui_phone::{Effect, Intent, Screen};
use systemprompt_ui_sections::settings::{
    Change, SettingsIntent, SettingsProblem, SettingsSection, ThemeChoice,
};
use systemprompt_ui_views::settings::grouped::NOTICE_KEY;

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
fn settings_lists_every_page_keeps_a_choice_and_asks_before_signing_out() {
    let (mut state, _) = signed_in(COMPACT);
    state.routes.reset(Screen::Preferences);
    state.preferences.phase = ListPhase::Content;
    state.preferences.instance = "acme.example".to_owned();
    state.preferences.version = "0.87.0".to_owned();
    let mut rt = run(state, COMPACT, false);
    for page in SettingsSection::ALL {
        let listed = has(&rt, &format!("section-{}", page.id()));
        assert_eq!(
            listed,
            page != SettingsSection::Shortcuts,
            "{page:?}: a phone lists every page but the keyboard's"
        );
    }
    tap(&mut rt, "section-appearance");
    settle(&mut rt);
    assert_eq!(
        rt.state.routes.top(),
        &Screen::Setting(SettingsSection::Appearance)
    );
    tap(&mut rt, "scheme-dark");
    assert_eq!(
        find(&rt, "scheme-dark").label.as_deref(),
        Some("Dark, chosen"),
        "the choice is drawn at once"
    );
    rt.update(|s, _| {
        s.back();
    });
    settle(&mut rt);
    tap(&mut rt, "section-notifications");
    settle(&mut rt);
    tap(&mut rt, "push");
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
    assert!(has(&rt, SHEET_KEY), "sign out asks first, in a sheet");
    assert!(!rt.state.sent.contains(&Intent::SignOut));
    let mut backed = false;
    rt.update(|s, _| backed = s.back());
    assert!(backed, "back puts the question away");
    settle(&mut rt);
    assert!(!has(&rt, SHEET_KEY));
    tap(&mut rt, "sign-out");
    settle(&mut rt);
    tap(&mut rt, "confirm-sign-out");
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
fn a_choice_the_client_saves_settles_when_its_preferences_answer() {
    let (mut state, _) = signed_in(COMPACT);
    state.routes.reset(Screen::Preferences);
    let mut rt = run(state, COMPACT, false);
    let dark = Change::Scheme(ThemeChoice::Dark);
    rt.update({
        let dark = dark.clone();
        move |s, _| s.settings_intent(SettingsIntent::Set(dark))
    });
    settle(&mut rt);
    assert!(rt.state.settings.page.saving(&dark));
    rt.update(|s, _| s.preferences.theme = ThemeWord::Dark);
    settle(&mut rt);
    assert!(!rt.state.settings.page.saving(&dark));
    assert_eq!(rt.state.settings.page.notice, None);
    let light = Change::Scheme(ThemeChoice::Light);
    rt.update(move |s, _| {
        s.settings_intent(SettingsIntent::Set(light));
        s.preferences.save_failed = true;
    });
    settle(&mut rt);
    assert_eq!(
        rt.state.settings.page.notice.map(|n| n.problem),
        Some(SettingsProblem::NotKept),
        "a save the client could not make is said"
    );
    assert_eq!(
        rt.state.settings.page.look.ready().map(|look| look.scheme),
        Some(ThemeChoice::Dark),
        "and the choice goes back to the one kept"
    );
}

#[test]
fn what_a_phone_cannot_serve_says_why_in_place() {
    let (mut state, platform) = signed_in(COMPACT);
    state.routes.reset(Screen::Preferences);
    state.preferences.version = "0.87.0".to_owned();
    let mut rt = run(state, COMPACT, false);
    tap(&mut rt, "section-models");
    settle(&mut rt);
    let reason = find(&rt, "reason").label.clone().unwrap_or_default();
    assert!(reason.contains("this phone"), "{reason}");
    assert!(!has(&rt, "retry"), "what is withheld cannot be retried");
    rt.update(|s, _| {
        s.back();
    });
    settle(&mut rt);
    tap(&mut rt, "section-about");
    settle(&mut rt);
    assert_eq!(
        find(&rt, "copy-diagnostics").label.as_deref(),
        Some("Copy diagnostics"),
        "the action has its words"
    );
    tap(&mut rt, "copy-diagnostics");
    assert!(has(&rt, NOTICE_KEY), "a copy the phone cannot make says so");
    rt.update(|s, _| {
        s.back();
    });
    settle(&mut rt);
    rt.update(|s, _| s.settings_intent(SettingsIntent::Set(Change::Language(Locale::Nl))));
    settle(&mut rt);
    assert_eq!(rt.state.locale, Locale::Nl);
    assert_eq!(rt.state.settings.page.notice, None, "the device kept it");
    assert!(
        platform
            .effects()
            .contains(&Effect::Kept(LOOK_KEY.to_owned()))
    );
    assert_eq!(
        KeptLook::read(&rt.state.settings.look.kept(Locale::Nl)),
        (KeptLook::default(), Some(Locale::Nl)),
        "what is kept reads back"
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
