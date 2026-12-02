//! The sign-in flow drawn in each language.

use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::rune::{Cx, El, Env, Runtime, TextEdit};
use systemprompt_ui_components::theme::{Embedded, Tokens, UiTheme};

use super::model::Insets;
use super::{STEP_HEADING, SignInIntent, SignInModel, SignInStage, sign_in};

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

struct Gate {
    address: TextEdit,
    stage: SignInStage,
    locale: Locale,
}

const fn address(gate: &mut Gate) -> &mut TextEdit {
    &mut gate.address
}

fn ignore(_: &mut Gate, _: SignInIntent) {}

fn view(gate: &Gate, _: &mut Cx<Gate>) -> El {
    let model = SignInModel {
        stage: gate.stage.clone(),
        address: &gate.address,
        default_instance: None,
        known: &[],
        insets: Insets::default(),
        locale: gate.locale,
    };
    sign_in(tokens(), &model, address, SizeClass::Regular, ignore)
}

fn gate(stage: SignInStage, locale: Locale) -> Gate {
    Gate {
        address: TextEdit::default(),
        stage,
        locale,
    }
}

#[test]
fn the_sign_in_flow_speaks_each_language() {
    let want = [
        (Locale::En, "Welcome to Enterprise Demo", "Your instance"),
        (
            Locale::Es,
            "Te damos la bienvenida a Enterprise Demo",
            "Tu instancia",
        ),
        (
            Locale::Fr,
            "Bienvenue dans Enterprise Demo",
            "Votre instance",
        ),
        (Locale::Nl, "Welkom bij Enterprise Demo", "Je instantie"),
    ];
    let instance = SignInStage::Instance {
        checking: false,
        problem: None,
    };
    for (locale, welcome, step) in want {
        assert_eq!(
            label(gate(SignInStage::Welcome, locale), view, STEP_HEADING),
            welcome
        );
        assert_eq!(
            label(gate(instance.clone(), locale), view, STEP_HEADING),
            step
        );
    }
}
