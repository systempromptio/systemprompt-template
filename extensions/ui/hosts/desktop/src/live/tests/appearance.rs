//! The native appearance follows the scheme chosen in Settings: Light under
//! a dark system draws light and asks the system for light chrome, and System
//! hands the choice back to the system.

use systemprompt_ui_views::components::theme::rune::ColorScheme;
use systemprompt_ui_views::settings::ThemeChoice;

use super::signed_in;
use crate::platform::appearance::{NONE, apply_step, scheme_of};

#[test]
fn light_chosen_under_a_dark_system_is_light_everywhere() {
    let mut app = signed_in();
    app.set_theme(ThemeChoice::Light);
    assert!(!app.dark(true), "the tokens stay light");
    assert_eq!(scheme_of(app.settings.theme), ColorScheme::Light);
}

#[test]
fn dark_chosen_under_a_light_system_is_dark_everywhere() {
    let mut app = signed_in();
    app.set_theme(ThemeChoice::Dark);
    assert!(app.dark(false));
    assert_eq!(scheme_of(app.settings.theme), ColorScheme::Dark);
}

#[test]
fn system_follows_the_system_again() {
    let mut app = signed_in();
    app.set_theme(ThemeChoice::Light);
    app.set_theme(ThemeChoice::System);
    assert!(app.dark(true));
    assert!(!app.dark(false));
    assert_eq!(scheme_of(app.settings.theme), ColorScheme::System);
}

#[test]
fn the_system_is_asked_only_when_the_choice_changes() {
    let mut applied = NONE;
    let mut asked = Vec::new();
    for choice in [ThemeChoice::Light, ThemeChoice::Light, ThemeChoice::System] {
        let (now, apply) = apply_step(applied, choice);
        applied = now;
        asked.push(apply);
    }
    assert_eq!(asked, [true, false, true]);
}
