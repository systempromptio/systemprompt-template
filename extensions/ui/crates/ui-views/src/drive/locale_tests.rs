//! The Drive page drawn in each of the four languages.

use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Embedded;
use systemprompt_ui_components::theme::rune::{Cx, El, Env, Runtime, TextEdit};
use systemprompt_ui_tour::probe::{find, tokens};

use super::{DriveHost, DriveIntent, DrivePage, drive_page};

const PANE: (f32, f32) = (480.0, 900.0);

struct App {
    page: DrivePage,
    search: TextEdit,
}

const fn read(app: &App) -> &DrivePage {
    &app.page
}

const fn search(app: &mut App) -> &mut TextEdit {
    &mut app.search
}

fn send(_: &mut App, _: DriveIntent) {}

fn app(locale: Locale) -> App {
    App {
        page: DrivePage {
            locale,
            ..DrivePage::default()
        },
        search: TextEdit::default(),
    }
}

fn view(app: &App, _: &mut Cx<App>) -> El {
    let host = DriveHost { read, search, send };
    drive_page(
        tokens(Embedded::Systemprompt, false),
        &app.page,
        &app.search,
        host,
        SizeClass::Regular,
    )
}

fn label(locale: Locale) -> String {
    let mut rt = Runtime::new(app(locale), view, PANE, Env::new(false, 2.0));
    rt.frame(0.0);
    find(&rt, "drive-toolbar").label.unwrap_or_default()
}

#[test]
fn the_view_speaks_each_language() {
    let expected = [
        (Locale::En, "Search documents"),
        (Locale::Es, "Buscar documentos"),
        (Locale::Fr, "Rechercher des documents"),
        (Locale::Nl, "Documenten zoeken"),
    ];
    for (locale, words) in expected {
        assert_eq!(label(locale), words, "{locale:?}");
    }
}
