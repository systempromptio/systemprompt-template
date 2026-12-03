//! The Brain page drawn in each of the four languages.

use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Embedded;
use systemprompt_ui_components::theme::rune::{Cx, El, Env, Runtime, TextEdit};
use systemprompt_ui_tour::probe::{find, tokens};

use super::{BrainHost, BrainIntent, BrainPage, brain_page};

const PANE: (f32, f32) = (480.0, 900.0);

struct App {
    page: BrainPage,
    search: TextEdit,
}

const fn search(app: &mut App) -> &mut TextEdit {
    &mut app.search
}

const fn graph(app: &mut App) -> &mut systemprompt_ui_components::graph::GraphState {
    &mut app.page.graph
}

fn send(_: &mut App, _: BrainIntent) {}

fn slot(app: &mut App, _: usize) -> &mut TextEdit {
    &mut app.search
}

fn app(locale: Locale) -> App {
    App {
        page: BrainPage {
            locale,
            ..BrainPage::default()
        },
        search: TextEdit::default(),
    }
}

fn view(app: &App, _: &mut Cx<App>) -> El {
    let host = BrainHost {
        search,
        graph,
        send,
        subject: search,
        field: slot,
        edit_field: slot,
        note: search,
        find: search,
    };
    brain_page(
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
    find(&rt, "brain-loading").label.unwrap_or_default()
}

#[test]
fn the_view_speaks_each_language() {
    let expected = [
        (Locale::En, "Loading the Brain"),
        (Locale::Es, "Cargando el Brain"),
        (Locale::Fr, "Chargement du Brain"),
        (Locale::Nl, "De Brain wordt geladen"),
    ];
    for (locale, words) in expected {
        assert_eq!(label(locale), words, "{locale:?}");
    }
}
