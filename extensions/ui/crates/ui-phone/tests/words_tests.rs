// The phone's own words follow the language the person chose: the bar, a
// section's page and the sign-in card say them in that language, so no
// screen keeps an English sentence of its own.

use systemprompt_ui_phone::Screen;
use systemprompt_ui_phone::components::locale::Locale;
use systemprompt_ui_phone::model::{ListPhase, SignInStage};
use systemprompt_ui_phone::view::PAGE_TITLE_KEY;

use crate::support::{COMPACT, find, phone, run, signed_in, words};

#[test]
fn the_runs_page_speaks_the_chosen_language() {
    let (mut state, _) = signed_in(COMPACT);
    state.locale = Locale::Es;
    state.routes.reset(Screen::Runs);
    state.runs.phase = ListPhase::Empty;
    let rt = run(state, COMPACT, false);
    assert_eq!(
        find(&rt, PAGE_TITLE_KEY).label.as_deref(),
        Some("Ejecuciones")
    );
    assert_eq!(
        find(&rt, systemprompt_ui_phone::view::CREATE_KEY)
            .label
            .as_deref(),
        Some("Iniciar una ejecución")
    );
    assert_eq!(
        find(&rt, "run-filter").label.as_deref(),
        Some("Mostrar ejecuciones")
    );
    let said = words(&rt);
    assert!(said.contains("Todavía no hay ejecuciones."), "{said}");
    assert!(!said.contains("No runs yet."), "{said}");
}

#[test]
fn a_failed_list_and_its_retry_speak_the_chosen_language() {
    let (mut state, _) = signed_in(COMPACT);
    state.locale = Locale::Nl;
    state.routes.reset(Screen::Runs);
    state.runs.phase = ListPhase::Error {
        cause: "x".to_owned(),
        offline: false,
    };
    let rt = run(state, COMPACT, false);
    let said = words(&rt);
    assert!(said.contains("Dit kon niet worden geladen"), "{said}");
    assert!(said.contains("Opnieuw proberen"), "{said}");
}

#[test]
fn the_sign_in_card_speaks_the_chosen_language() {
    let (mut state, _) = phone(COMPACT);
    state.locale = Locale::Fr;
    state.signin = SignInStage::Options {
        instance: "Acme".to_owned(),
        browser: true,
        pairing: true,
    };
    let rt = run(state, COMPACT, false);
    assert_eq!(
        find(&rt, "signin-heading").label.as_deref(),
        Some("Se connecter à Acme")
    );
    assert_eq!(
        find(&rt, "browser").label.as_deref(),
        Some("Continuer dans le navigateur")
    );
    assert_eq!(
        find(&rt, "pairing").label.as_deref(),
        Some("Utiliser un code d'appairage")
    );
}
