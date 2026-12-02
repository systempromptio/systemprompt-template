//! The approvals page drawn in each language.

use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::rune::{Cx, El, Env, Runtime};
use systemprompt_ui_components::theme::{Embedded, Tokens, UiTheme};

use super::{APPROVALS_HEADING, ApprovalsIntent, ApprovalsModel, approvals};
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

fn ignore(_: &mut ApprovalsModel, _: ApprovalsIntent) {}

fn view(model: &ApprovalsModel, _: &mut Cx<ApprovalsModel>) -> El {
    approvals(tokens(), model, SizeClass::Regular, ignore)
}

fn model(locale: Locale) -> ApprovalsModel {
    ApprovalsModel {
        load: PageLoad::Ready,
        locale,
        ..ApprovalsModel::default()
    }
}

#[test]
fn the_approvals_page_speaks_each_language() {
    let want = [
        (Locale::En, "Approvals"),
        (Locale::Es, "Aprobaciones"),
        (Locale::Fr, "Approbations"),
        (Locale::Nl, "Goedkeuringen"),
    ];
    for (locale, title) in want {
        assert_eq!(label(model(locale), view, APPROVALS_HEADING), title);
    }
}
