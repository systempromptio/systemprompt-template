// The collab parts drawn: every notice at every size, brand and scheme, the
// offline strip's Try now sending the retry, the presence faces with who is
// where, remote carets and selections painted in a block in each person's
// colour with their names beside it, and every intent bound in every language.

use systemprompt_identifiers::UserId;
use systemprompt_ui_views::components::locale::Locale;
use systemprompt_ui_views::components::theme::Embedded;
use systemprompt_ui_views::components::theme::rune::motion_gate::Run;
use systemprompt_ui_views::components::theme::rune::{Cx, El, Runtime, col, rich};
use systemprompt_ui_views::components::theme::rune_kit::root;
use systemprompt_ui_views::editor::collab::{
    CollabFace, CollabIntent, CollabMark, CollabNotice as N, CollabPeerKey, PresenceMode,
    caret_tags, collab_bindings, collab_notice, presence_faces, with_remote_marks,
};
use systemprompt_ui_views::frame::SizeClass;

use crate::views_support::{
    BRAND, REGULAR, assert_state, assert_still, find, has, matrix, run, sizes, tokens,
};

const TEXT: &str = "Plan the quarter";

struct App {
    brand: Embedded,
    dark: bool,
    size: SizeClass,
    locale: Locale,
    notice: N,
    faces: Vec<CollabFace>,
    marks: Vec<CollabMark>,
    intents: Vec<CollabIntent>,
}

fn send(app: &mut App, intent: CollabIntent) {
    app.intents.push(intent);
}

fn view(app: &App, _: &mut Cx<App>) -> El {
    let t = tokens(app.brand, app.dark);
    let body = rich(TEXT.to_owned(), Vec::new()).key("collab-block");
    let mut page = col()
        .key("collab-page")
        .w_full()
        .child(collab_notice(t, app.locale, app.notice, (app.size, send)))
        .child(with_remote_marks(t, body, TEXT, &app.marks));
    if let Some(faces) = presence_faces(t, app.locale, &app.faces, app.size) {
        page = page.child(faces);
    }
    if let Some(tags) = caret_tags(t, app.locale, &app.marks, app.size) {
        page = page.child(tags);
    }
    root(page, Vec::new())
}

fn face(user: &str, assistant: bool, place: Option<&str>) -> CollabFace {
    CollabFace {
        row: user.to_owned(),
        user: UserId::new(user),
        name: user.to_uppercase(),
        mode: PresenceMode::Editing,
        assistant,
        place: place.map(str::to_owned),
    }
}

fn mark(user: &str, caret: usize, selection: Option<std::ops::Range<usize>>) -> CollabMark {
    CollabMark {
        key: CollabPeerKey {
            user: UserId::new(user),
            agent: None,
        },
        name: user.to_uppercase(),
        agent: false,
        caret,
        selection,
    }
}

fn app(brand: Embedded, dark: bool, size: SizeClass, notice: N) -> App {
    App {
        brand,
        dark,
        size,
        locale: Locale::En,
        notice,
        faces: vec![
            face("ana", false, Some("Intro")),
            face("ana", true, None),
            face("bo", false, None),
            face("cy", false, None),
        ],
        marks: vec![mark("ana", 4, Some(0..4)), mark("bo", TEXT.len(), None)],
        intents: Vec::new(),
    }
}

const NOTICES: [N; 14] = [
    N::Connecting,
    N::Saved,
    N::Saving,
    N::Unsaved,
    N::Contended,
    N::CatchingUp,
    N::Reconnecting,
    N::Offline { waiting: 3 },
    N::Refused,
    N::AccessChanged,
    N::Revoked,
    N::Unavailable,
    N::ReadOnly,
    N::CommentOnly,
];

#[test]
fn every_notice_draws_at_every_size_brand_and_scheme() {
    for (brand, dark) in matrix() {
        for (size, window) in sizes() {
            for notice in NOTICES {
                let rt = run(app(brand, dark, size, notice), view, window, dark);
                assert_still(&rt);
                assert_state(&rt, size);
                assert!(has(&rt, "collab-notice"), "{notice:?} draws");
                assert!(has(&rt, "collab-presence"));
                assert!(has(&rt, "collab-carets"));
            }
        }
    }
}

#[test]
fn every_notice_says_its_words_in_every_language() {
    for locale in [Locale::En, Locale::Es, Locale::Fr, Locale::Nl] {
        for notice in NOTICES {
            assert_ne!(notice.say(locale), "");
        }
    }
    assert!(N::Offline { waiting: 3 }.say(Locale::En).contains('3'));
    assert_eq!(N::Offline { waiting: 0 }.say(Locale::En), "Offline");
}

#[test]
fn try_now_on_the_offline_strip_sends_the_retry() {
    let mut rt = run(
        app(BRAND, false, SizeClass::Regular, N::Offline { waiting: 1 }),
        view,
        REGULAR,
        false,
    );
    Run::tap(&mut rt, "collab-retry");
    rt.frame(0.0);
    let sent = crate::views_support::read(&mut rt, |a| a.intents.clone());
    assert_eq!(sent, vec![CollabIntent::RetryNow]);
}

#[test]
fn a_refused_session_offers_the_sign_in_and_no_browser() {
    let mut rt = run(
        app(BRAND, false, SizeClass::Regular, N::Unavailable),
        view,
        REGULAR,
        false,
    );
    for locale in [Locale::En, Locale::Es, Locale::Fr, Locale::Nl] {
        let said = N::Unavailable.say(locale).to_lowercase();
        assert!(!said.contains("brows") && !said.contains("naveg"), "{said}");
    }
    Run::tap(&mut rt, "collab-sign-in");
    rt.frame(0.0);
    let sent = crate::views_support::read(&mut rt, |a| a.intents.clone());
    assert_eq!(sent, vec![CollabIntent::SignIn]);
}

#[test]
fn the_faces_say_who_is_here_and_where() {
    let rt: Runtime<App> = run(
        app(BRAND, false, SizeClass::Regular, N::Saved),
        view,
        REGULAR,
        false,
    );
    let label = find(&rt, "collab-presence").label.unwrap_or_default();
    assert!(label.contains("ANA (editing), at “Intro”"), "{label}");
    assert!(label.contains("Claude Code for ANA (editing)"), "{label}");
    assert!(has(&rt, "collab-face-ana"));
    assert!(!has(&rt, "collab-face-cy"), "past three faces it counts");
}

#[test]
fn each_remote_caret_is_named_beside_the_block() {
    let rt: Runtime<App> = run(
        app(BRAND, false, SizeClass::Regular, N::Saved),
        view,
        REGULAR,
        false,
    );
    assert_eq!(
        find(&rt, "collab-caret-ana").label.as_deref(),
        Some("ANA is here")
    );
    assert!(has(&rt, "collab-caret-bo"));
    assert!(has(&rt, "collab-block"));
}

#[test]
fn every_collab_intent_is_bound_in_every_language() {
    for locale in [Locale::En, Locale::Es, Locale::Fr, Locale::Nl] {
        assert_eq!(collab_bindings(locale).len(), 4);
    }
}
