//! The Home page drawn in each language.

use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::rune::{Cx, El, Env, Runtime};
use systemprompt_ui_components::theme::{Embedded, Tokens, UiTheme};
use systemprompt_ui_screens::sidebar::{EmptyList, SidebarModel};

use super::{HomeParts, home_page};
use crate::frame::{FrameIntent, TitleBarStatus};

// Why: a desktop window, wide enough that no label truncates.
const WINDOW: (f32, f32) = (1280.0, 800.0);
const SCALE: f32 = 2.0;

fn tokens() -> &'static Tokens {
    UiTheme::embedded(Embedded::Systemprompt).tokens(false)
}

fn label<S: 'static>(state: S, view: fn(&S, &mut Cx<S>) -> El, key: &str) -> String {
    let mut rt = Runtime::new(state, view, WINDOW, Env::new(false, SCALE));
    rt.frame(0.0);
    rt.elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some(key))
        .and_then(|e| e.label)
        .unwrap_or_default()
}

struct Page {
    locale: Locale,
}

fn ignore(_: &mut Page, _: FrameIntent) {}

fn view(page: &Page, _: &mut Cx<Page>) -> El {
    let status = TitleBarStatus {
        instance: None,
        sync: None,
        status_open: false,
        switcher: None,
        palette: None,
        window_controls: 0.0,
        pane: None,
        key_review: false,
        locale: page.locale,
    };
    let parts = HomeParts {
        search: None,
        project: None,
        destinations: &[],
        status,
        signed_in: false,
        failed: None,
        account_menu: None,
        session_menu: None,
    };
    let model = SidebarModel::Empty(EmptyList::NoSessions);
    let mut layer = Vec::new();
    home_page(
        tokens(),
        &model,
        parts,
        (SizeClass::Regular, ignore),
        &mut layer,
    )
}

fn keys(locale: Locale) -> Vec<String> {
    let mut rt = Runtime::new(Page { locale }, view, WINDOW, Env::new(false, SCALE));
    rt.frame(0.0);
    rt.elements().into_iter().filter_map(|e| e.key).collect()
}

#[test]
fn the_home_page_stands_on_the_scaffold_with_new_session_in_its_header() {
    let got = keys(Locale::En);
    for part in [
        "home-page-column",
        "home-page-title",
        "home-page-description",
        "home-page-actions",
        "home-new-session",
        "home-columns",
        "home-projects",
        "group-home-project-card",
        "home-sessions",
        "home-sessions-card",
        "sessions-empty",
        "sessions-empty-glyph",
        "sessions-empty-title",
    ] {
        assert!(
            got.iter().any(|k| k == part),
            "the home page draws no {part}"
        );
    }
    for gone in [
        "home-column",
        "home-sessions-head",
        "home-empty-new-session",
    ] {
        assert!(
            !got.iter().any(|k| k == gone),
            "the home page still draws {gone}"
        );
    }
}

#[test]
fn an_empty_project_names_what_is_missing_in_each_language() {
    let want = [
        (Locale::En, "No sessions yet"),
        (Locale::Es, "Aún no hay sesiones"),
        (Locale::Fr, "Aucune session pour l’instant"),
        (Locale::Nl, "Nog geen sessies"),
    ];
    for (locale, title) in want {
        assert_eq!(label(Page { locale }, view, "sessions-empty"), title);
    }
}

#[test]
fn the_home_page_speaks_each_language() {
    let want = [
        (Locale::En, "Home", "Sessions"),
        (Locale::Es, "Inicio", "Sesiones"),
        (Locale::Fr, "Accueil", "Sessions"),
        (Locale::Nl, "Start", "Sessies"),
    ];
    for (locale, page, sessions) in want {
        assert_eq!(label(Page { locale }, view, "home-page"), page);
        assert_eq!(
            label(Page { locale }, view, "home-sessions-label"),
            sessions
        );
    }
}
