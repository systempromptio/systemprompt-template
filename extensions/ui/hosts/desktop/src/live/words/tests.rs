//! The window's own words follow the language chosen in Settings: the
//! palette's entries, a toast and the menu bar, in each of the four.

use systemprompt_ui_views::components::locale::parity::assert_parity;
use systemprompt_ui_views::components::locale::{Catalogue, Locale};
use systemprompt_ui_views::components::shortcut::Platform;
use systemprompt_ui_views::frame::{FrameOffers, MenuBarEntry};
use systemprompt_ui_views::settings::{SettingsIntent, SettingsSection};

use super::HostWords;
use crate::live::tests::{failed, signed_in};
use crate::live::{Event, LiveApp, menubar, palette, settings_intents};

const LOCALES: [Locale; 4] = [Locale::En, Locale::Es, Locale::Fr, Locale::Nl];

fn speaking(locale: Locale) -> LiveApp {
    let mut app = signed_in();
    settings_intents::apply(&mut app, SettingsIntent::SetLocale(locale));
    app.take_effects();
    app
}

fn palette_labels(app: &LiveApp) -> Vec<String> {
    palette::entries(app, FrameOffers::ALL, &app.destinations())
        .into_iter()
        .map(|entry| entry.label)
        .collect()
}

fn menu_labels(app: &LiveApp) -> Vec<String> {
    let listed = app.destinations();
    menubar::model(app, &listed, FrameOffers::ALL, Platform::Other)
        .menus
        .iter()
        .flat_map(|menu| &menu.entries)
        .filter_map(|entry| match entry {
            MenuBarEntry::Item(item) => Some(item.label.clone()),
            MenuBarEntry::Separator(_) => None,
        })
        .collect()
}

#[test]
fn every_language_answers_every_key_with_the_same_placeholders() {
    assert_parity::<HostWords>();
}

#[test]
fn the_palette_a_toast_and_the_menu_bar_speak_the_chosen_language() {
    let english = speaking(Locale::En);
    let english_menu = menu_labels(&english);
    for locale in LOCALES {
        let mut app = speaking(locale);
        let listed = palette_labels(&app);
        let section = HostWords::SettingsSection.say(
            locale,
            &[("section", SettingsSection::About.title_in(locale))],
        );
        for word in [
            HostWords::ChooseModel.text(locale),
            HostWords::LightScheme.text(locale),
            HostWords::SignOut.text(locale),
            section.as_str(),
        ] {
            assert!(
                listed.iter().any(|l| l == word),
                "{locale:?}: {word} in {listed:?}"
            );
        }
        let menu = menu_labels(&app);
        assert_eq!(
            menubar::model(&app, &app.destinations(), FrameOffers::ALL, Platform::Other).locale,
            locale
        );
        assert!(menu.len() == english_menu.len() && !menu.is_empty());
        assert_eq!(
            locale == Locale::En,
            menu == english_menu,
            "{locale:?}: {menu:?}"
        );
        app.on(Event::LogsRevealed(Err(failed("no file manager"))));
        let shown = app.toasts.queue.shown();
        assert_eq!(shown.len(), 1);
        assert_eq!(shown[0].spec.title, HostWords::LogsNotShown.text(locale));
        if locale != Locale::En {
            assert_ne!(
                HostWords::LogsNotShown.text(locale),
                HostWords::LogsNotShown.text(Locale::En)
            );
        }
    }
}
