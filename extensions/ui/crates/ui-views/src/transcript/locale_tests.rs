//! The transcript drawn in each of the four languages names its controls in
//! that language.

use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::rune::{Cx, El, Env, Runtime};
use systemprompt_ui_components::theme::{Embedded, Tokens, UiTheme};

use super::{Load, TranscriptHost, TranscriptIntent, TranscriptState, transcript};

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

const fn read(state: &TranscriptState) -> &TranscriptState {
    state
}

const fn write(state: &mut TranscriptState) -> &mut TranscriptState {
    state
}

fn ignore(_: &mut TranscriptState, _: TranscriptIntent) {}

fn view(state: &TranscriptState, _: &mut Cx<TranscriptState>) -> El {
    let host = TranscriptHost {
        read,
        write,
        send: ignore,
    };
    transcript(tokens(), state, host, SizeClass::Regular)
}

#[test]
fn loading_and_offline_read_in_each_language() {
    let cases = [
        (Locale::En, "Loading the conversation", "Offline"),
        (Locale::Es, "Cargando la conversación", "Sin conexión"),
        (Locale::Fr, "Chargement de la conversation", "Hors ligne"),
        (Locale::Nl, "Het gesprek wordt geladen", "Offline"),
    ];
    for (locale, loading, offline) in cases {
        let said = labels(
            TranscriptState {
                load: Load::Loading,
                locale,
                ..TranscriptState::default()
            },
            view,
        );
        assert!(said.iter().any(|l| l == loading), "{locale:?}: {said:?}");
        let said = labels(
            TranscriptState {
                load: Load::Offline,
                locale,
                ..TranscriptState::default()
            },
            view,
        );
        assert!(
            said.iter().any(|l| l.starts_with(offline)),
            "{locale:?}: {said:?}"
        );
    }
}
