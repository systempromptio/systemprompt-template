//! A run page drawn in each language.

use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::rune::{Cx, El, Env, Runtime};
use systemprompt_ui_components::theme::{Embedded, Tokens, UiTheme};

use super::{OutputsModel, outputs};
use crate::governance::PageLoad;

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

fn ignore(_: &mut OutputsModel) {}

fn view(model: &OutputsModel, _: &mut Cx<OutputsModel>) -> El {
    outputs(tokens(), model, SizeClass::Regular, ignore)
}

fn model(locale: Locale) -> OutputsModel {
    OutputsModel {
        load: PageLoad::Ready,
        outputs: Vec::new(),
        locale,
    }
}

#[test]
fn the_outputs_page_speaks_each_language() {
    let want = [
        (Locale::En, "Outputs", "This run has produced no outputs."),
        (
            Locale::Es,
            "Resultados",
            "Esta ejecución no ha producido resultados.",
        ),
        (
            Locale::Fr,
            "Résultats",
            "Cette exécution n'a produit aucun résultat.",
        ),
        (
            Locale::Nl,
            "Uitvoer",
            "Deze run heeft geen uitvoer opgeleverd.",
        ),
    ];
    for (locale, title, empty) in want {
        assert_eq!(label(model(locale), view, "outputs-heading"), title);
        assert_eq!(label(model(locale), view, "outputs-empty"), empty);
    }
}
