//! The hello window drawn in each language.

use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_components::theme::rune::{Cx, El, Env, Runtime};

use super::{State, view};

// Why: a desktop window, wide enough that no label truncates.
const WINDOW: (f32, f32) = (1280.0, 800.0);
const SCALE: f32 = 2.0;

fn label<S: 'static>(state: S, view: fn(&S, &mut Cx<S>) -> El, key: &str) -> String {
    let mut rt = Runtime::new(state, view, WINDOW, Env::new(false, SCALE));
    rt.frame(0.0);
    rt.elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some(key))
        .and_then(|e| e.label)
        .unwrap_or_default()
}

#[test]
fn the_greeting_speaks_each_language() {
    let want = [
        (Locale::En, "Greeting"),
        (Locale::Es, "Saludo"),
        (Locale::Fr, "Salutation"),
        (Locale::Nl, "Begroeting"),
    ];
    for (locale, named) in want {
        assert_eq!(label(State { locale }, view, "greeting"), named);
    }
}
