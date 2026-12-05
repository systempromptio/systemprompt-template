//! The composer drawn in each of the four languages names its controls in that
//! language.

use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::rune::{Cx, El, Env, Runtime};
use systemprompt_ui_components::theme::{Embedded, Tokens, UiTheme};

use systemprompt_models::session::run::EffortLevel;

use super::{ComposerHost, ComposerIntent, ComposerOffers, ComposerState, Placement, composer};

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

#[derive(Debug, Default)]
struct Host {
    composer: ComposerState,
}

const fn lens(host: &mut Host) -> &mut ComposerState {
    &mut host.composer
}

fn ignore(_: &mut Host, _: ComposerIntent) {}

fn view(host: &Host, _: &mut Cx<Host>) -> El {
    let lent = ComposerHost {
        state: lens,
        send: ignore,
        offers: ComposerOffers::ALL,
    };
    composer(
        tokens(),
        &host.composer,
        lent,
        SizeClass::Regular,
        Placement::Docked,
    )
}

#[test]
fn send_and_attach_are_named_in_each_language() {
    let cases = [
        (Locale::En, "Send", "Attach files"),
        (Locale::Es, "Enviar", "Adjuntar archivos"),
        (Locale::Fr, "Envoyer", "Joindre des fichiers"),
        (Locale::Nl, "Versturen", "Bestanden bijvoegen"),
    ];
    for (locale, send, attach) in cases {
        let host = Host {
            composer: ComposerState {
                locale,
                ..ComposerState::default()
            },
        };
        let said = labels(host, view);
        assert!(said.iter().any(|l| l == send), "{locale:?}: {said:?}");
        assert!(said.iter().any(|l| l == attach), "{locale:?}: {said:?}");
    }
}

fn offering(locale: Locale, effort: Option<&str>, open: bool) -> Host {
    Host {
        composer: ComposerState {
            locale,
            model: Some("Opus".to_owned()),
            efforts: ["low", "medium", "high", "max"]
                .into_iter()
                .map(EffortLevel::new)
                .collect(),
            effort: effort.map(EffortLevel::new),
            picking_effort: open,
            ..ComposerState::default()
        },
    }
}

#[test]
fn the_effort_chip_names_its_level_in_each_language() {
    let cases = [
        (Locale::En, "Effort: Automatic", "Effort: High"),
        (Locale::Es, "Esfuerzo: Automático", "Esfuerzo: Alto"),
        (Locale::Fr, "Effort : Automatique", "Effort : Élevé"),
        (Locale::Nl, "Inspanning: Automatisch", "Inspanning: Hoog"),
    ];
    for (locale, default, high) in cases {
        let said = labels(offering(locale, None, false), view);
        assert!(said.iter().any(|l| l == default), "{locale:?}: {said:?}");
        let said = labels(offering(locale, Some("high"), false), view);
        assert!(said.iter().any(|l| l == high), "{locale:?}: {said:?}");
    }
}

#[test]
fn the_open_chip_offers_every_level_in_each_language() {
    let cases = [
        (
            Locale::En,
            ["Automatic", "Low", "Medium", "High", "Maximum"],
        ),
        (
            Locale::Es,
            ["Automático", "Bajo", "Medio", "Alto", "Máximo"],
        ),
        (
            Locale::Fr,
            ["Automatique", "Faible", "Moyen", "Élevé", "Maximum"],
        ),
        (
            Locale::Nl,
            ["Automatisch", "Laag", "Gemiddeld", "Hoog", "Maximaal"],
        ),
    ];
    for (locale, levels) in cases {
        let closed = labels(offering(locale, None, false), view);
        assert!(
            !closed.iter().any(|l| l == levels[1]),
            "{locale:?}: {closed:?}"
        );
        let open = labels(offering(locale, None, true), view);
        for level in levels {
            assert!(
                open.iter().any(|l| l == level),
                "{locale:?} {level}: {open:?}"
            );
        }
    }
}

#[test]
fn a_model_with_no_levels_draws_no_effort_chip() {
    let mut host = offering(Locale::En, None, true);
    host.composer.efforts.clear();
    let said = labels(host, view);
    assert!(!said.iter().any(|l| l.starts_with("Effort")), "{said:?}");
}
