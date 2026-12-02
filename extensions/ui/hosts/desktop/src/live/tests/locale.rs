//! The language chosen in Settings reaches every view and the window file.

use systemprompt_ui_views::components::locale::Locale;
use systemprompt_ui_views::components::theme::rune::{Env, Runtime};
use systemprompt_ui_views::frame::FrameIntent;
use systemprompt_ui_views::settings::SettingsIntent;

use super::super::{Effect, LiveApp, intents, settings_intents, view};
use super::signed_in;

const WINDOW: (f32, f32) = (1400.0, 900.0);

fn said(app: LiveApp) -> Vec<String> {
    let mut rt = Runtime::new(app, view::view, WINDOW, Env::new(false, 1.0));
    rt.frame(0.0);
    rt.elements()
        .into_iter()
        .filter(|e| !e.exiting)
        .flat_map(|e| [e.label, e.text])
        .flatten()
        .collect()
}

#[test]
fn dutch_chosen_in_settings_is_saved_and_spoken_by_two_views() {
    let mut app = signed_in();
    intents::frame(&mut app, FrameIntent::NewSession);
    app.take_effects();
    settings_intents::apply(&mut app, SettingsIntent::SetLocale(Locale::Nl));
    assert_eq!(app.locale, Locale::Nl);
    let saved = app
        .take_effects()
        .into_iter()
        .any(|e| matches!(e, Effect::SavePrefs(prefs) if prefs.language.as_deref() == Some("nl")));
    assert!(saved, "the window file is written with the language");
    assert_eq!(app.prefs().locale(), Locale::Nl);
    let words = said(app);
    for dutch in ["Versturen", "Nieuwe sessie"] {
        assert!(
            words.iter().any(|w| w == dutch),
            "{dutch} is drawn: {words:?}"
        );
    }
}
