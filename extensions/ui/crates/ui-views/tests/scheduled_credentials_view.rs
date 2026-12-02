// The credentials pane drawn at every size and in every state, the add
// form with its masked secret, the expired and missing rows, the three
// questions, and every intent bound in every language.

use systemprompt_ui_views::components::locale::Locale;
use systemprompt_ui_views::components::theme::rune::TextEdit;
use systemprompt_ui_views::frame::SizeClass;
use systemprompt_ui_views::scheduled::credentials::{
    CREDENTIALS_KEY, CredentialsIntent as I, CredentialsLoad, credentials_bindings_in,
    credentials_dispatch,
};
use systemprompt_ui_views::transcript::RowRef;

use crate::scheduled_credentials_support::{app, pane, view};
use crate::views_support::{REGULAR, assert_state, find, has, run, sizes};

fn loads() -> Vec<CredentialsLoad> {
    vec![
        CredentialsLoad::Loading,
        CredentialsLoad::Ready,
        CredentialsLoad::Offline,
        CredentialsLoad::Refused {
            reason: "Credentials are managed by your admin".to_owned(),
        },
        CredentialsLoad::Failed {
            cause: "The vault did not answer".to_owned(),
        },
    ]
}

#[test]
fn every_state_draws_at_every_size() {
    for (size, window) in sizes() {
        for load in loads() {
            let mut p = pane();
            p.load = load.clone();
            let rt = run(app(p, size), view, window, false);
            assert_state(&rt, size);
            assert_eq!(find(&rt, CREDENTIALS_KEY).role, "region");
            let listed = matches!(load, CredentialsLoad::Ready | CredentialsLoad::Offline);
            assert_eq!(has(&rt, "credentials-list"), listed);
            assert_eq!(has(&rt, "credentials-add"), load == CredentialsLoad::Ready);
        }
    }
}

#[test]
fn expired_and_missing_rows_offer_save_again_and_the_managed_one_no_actions() {
    let rt = run(app(pane(), SizeClass::Regular), view, REGULAR, false);
    assert!(has(&rt, "credential-renew-c2"));
    assert!(has(&rt, "credential-renew-c3"));
    assert!(!has(&rt, "credential-renew-c1"));
    assert!(!has(&rt, "credential-revoke-managed"));
    assert!(has(&rt, "credential-managed-managed"));
    let mut empty = pane();
    empty.items.clear();
    let rt = run(app(empty, SizeClass::Regular), view, REGULAR, false);
    assert!(has(&rt, "credentials-empty"));
}

#[test]
fn the_secret_is_masked_and_never_echoed() {
    for (size, window) in sizes() {
        let mut p = pane();
        p.adding = true;
        p.secret = TextEdit::new("ghp_never_shown");
        let rt = run(app(p, size), view, window, false);
        assert_state(&rt, size);
        assert!(has(&rt, "credential-form"));
        assert!(
            rt.elements()
                .iter()
                .all(|e| !e.text.as_deref().unwrap_or("").contains("ghp_never"))
        );
    }
}

#[test]
fn each_question_draws_as_a_dialog() {
    for (intent, key) in [
        (
            I::Revoke(RowRef("c1".to_owned())),
            "credential-revoke-dialog",
        ),
        (
            I::OpenGrant(RowRef("c1".to_owned())),
            "credential-grant-dialog",
        ),
    ] {
        let mut host = app(pane(), SizeClass::Regular);
        credentials_dispatch(&mut host, intent);
        let rt = run(host, view, REGULAR, false);
        assert_eq!(find(&rt, key).role, "dialog");
    }
    let mut host = app(pane(), SizeClass::Regular);
    credentials_dispatch(&mut host, I::OpenAdd);
    host.pane.label = TextEdit::new("github");
    host.pane.secret = TextEdit::new("ghp_new");
    credentials_dispatch(&mut host, I::Save);
    let rt = run(host, view, REGULAR, false);
    assert!(has(&rt, "credential-replace-dialog"));
}

#[test]
fn every_intent_is_bound_in_every_language() {
    let en = credentials_bindings_in(Locale::En).len();
    for locale in [Locale::Es, Locale::Fr, Locale::Nl] {
        assert_eq!(credentials_bindings_in(locale).len(), en);
    }
    let mut host = app(pane(), SizeClass::Regular);
    for binding in credentials_bindings_in(Locale::En) {
        if let Some(intent) = binding.intent(Some(RowRef("c1".to_owned()))) {
            credentials_dispatch(&mut host, intent);
        }
    }
    assert_ne!(host.requests.len(), 0);
}
