//! The composer drawn in each of the four languages names its controls in that
//! language.

use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::rune::{Cx, El, Env, Runtime};
use systemprompt_ui_components::theme::{Embedded, Tokens, UiTheme};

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
