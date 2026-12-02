//! The composer's place drawn in each of the four languages names its controls
//! in that language.

use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::rune::{Cx, El, Env, Runtime, col};
use systemprompt_ui_components::theme::{Embedded, Tokens, UiTheme};

use super::{DockHost, DockIntent, DockNotice, DockState, slot_view};

// Why: a desktop window, the size the views' own tests draw at.
const WINDOW: (f32, f32) = (1024.0, 768.0);

fn tokens() -> &'static Tokens {
    UiTheme::embedded(Embedded::ALL[0]).tokens(false)
}

fn labels<S: 'static>(host: S, view: fn(&S, &mut Cx<S>) -> El) -> Vec<String> {
    let mut rt = Runtime::new(host, view, WINDOW, Env::new(false, 1.0));
    rt.frame(0.0);
    rt.elements()
        .into_iter()
        .filter(|e| !e.exiting)
        .flat_map(|e| [e.label, e.text])
        .flatten()
        .collect()
}

const fn lens(state: &mut DockState) -> &mut DockState {
    state
}

fn ignore(_: &mut DockState, _: DockIntent) {}

fn view(state: &DockState, _: &mut Cx<DockState>) -> El {
    let host = DockHost {
        state: lens,
        send: ignore,
    };
    slot_view(tokens(), state, SizeClass::Regular, host, col())
}

#[test]
fn an_expired_sign_in_reads_in_each_language() {
    let cases = [
        (Locale::En, "Sign-in expired", "Sign in again"),
        (Locale::Es, "Sesión caducada", "Volver a iniciar sesión"),
        (Locale::Fr, "Connexion expirée", "Se reconnecter"),
        (Locale::Nl, "Aanmelding verlopen", "Opnieuw aanmelden"),
    ];
    for (locale, title, action) in cases {
        let mut state = DockState {
            locale,
            ..DockState::default()
        };
        state.set_notice(DockNotice::SignInExpired { instance: None });
        let said = labels(state, view);
        assert!(said.iter().any(|l| l == title), "{locale:?}: {said:?}");
        assert!(said.iter().any(|l| l == action), "{locale:?}: {said:?}");
    }
}
