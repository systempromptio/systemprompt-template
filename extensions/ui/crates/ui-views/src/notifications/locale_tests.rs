//! The inbox drawn in each language.

use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::rune::{Cx, El, Env, Runtime};
use systemprompt_ui_components::theme::{Embedded, Tokens, UiTheme};

use super::{InboxModel, NotificationIntent, inbox};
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

fn ignore(_: &mut InboxModel, _: NotificationIntent) {}

fn view(model: &InboxModel, _: &mut Cx<InboxModel>) -> El {
    inbox(tokens(), model, SizeClass::Regular, ignore)
}

fn model(locale: Locale) -> InboxModel {
    InboxModel {
        load: PageLoad::Ready,
        locale,
        ..InboxModel::default()
    }
}

#[test]
fn the_inbox_speaks_each_language() {
    let want = [
        (Locale::En, "Nothing new."),
        (Locale::Es, "No hay nada nuevo."),
        (Locale::Fr, "Rien de nouveau."),
        (Locale::Nl, "Niets nieuws."),
    ];
    for (locale, empty) in want {
        assert_eq!(label(model(locale), view, "inbox-empty"), empty);
    }
}
