//! The frame's words in each language: the details panel and the palette.

use systemprompt_screens::governance::SyncLine;
use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::rune::{Cx, El, Env, Runtime};
use systemprompt_ui_components::theme::{Embedded, Tokens, UiTheme};

use super::{DetailFacts, FrameOffers, details_panel, palette_entries_in};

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

fn view(facts: &DetailFacts, _: &mut Cx<DetailFacts>) -> El {
    details_panel(tokens(), facts, SizeClass::Regular)
}

fn facts(locale: Locale) -> DetailFacts {
    DetailFacts {
        project: Some("workspace".to_owned()),
        model: None,
        mode: None,
        tokens: None,
        cost_microdollars: None,
        todos: Vec::new(),
        governance: SyncLine::Syncing,
        record: None,
        locale,
    }
}

#[test]
fn the_details_panel_speaks_each_language() {
    let want = [
        (Locale::En, "Details", "Project: workspace"),
        (Locale::Es, "Detalles", "Proyecto: workspace"),
        (Locale::Fr, "Détails", "Projet : workspace"),
        (Locale::Nl, "Details", "Project: workspace"),
    ];
    for (locale, list, project) in want {
        assert_eq!(label(facts(locale), view, "facts"), list);
        assert_eq!(label(facts(locale), view, "fact-project"), project);
    }
}

#[test]
fn the_palette_names_each_command_in_each_language() {
    let want = [
        (Locale::En, "Zoom in"),
        (Locale::Es, "Ampliar"),
        (Locale::Fr, "Zoom avant"),
        (Locale::Nl, "Inzoomen"),
    ];
    for (locale, zoom) in want {
        let entries = palette_entries_in(FrameOffers::ALL, locale);
        let found = entries
            .iter()
            .find(|e| e.id == "ZoomIn")
            .map(|e| e.label.as_str());
        assert_eq!(found, Some(zoom));
    }
}
