//! The Settings destination: listed working for a signed-in person and
//! opened from it or from the instance button, the scheme drawn at once,
//! written and read back (and put back when the write fails), the default
//! model, Sign out, what this window refuses with its cause, the build's
//! facts and their copy, and Back at each width.

use systemprompt_device::view::AccountStatus;
use systemprompt_ui_views::components::theme::Embedded;
use systemprompt_ui_views::frame::FrameIntent;
use systemprompt_ui_views::settings::{SaveState, SettingsIntent, SettingsSection, ThemeChoice};
use systemprompt_ui_views::transcript::RowRef;

use super::super::prefs::SavedScheme;
use super::super::settings::{
    BRAND_FIXED, BRAND_KEY, OFFERS, SCHEME_KEY, SETTINGS_ID, about_facts, apply, installed_brand,
};
use super::super::{Effect, Event, LiveApp, Page, Prefs, Start, intents};
use super::{account, failed, signed_in};

fn opened() -> LiveApp {
    let mut app = signed_in();
    intents::frame(
        &mut app,
        FrameIntent::OpenDestination(SETTINGS_ID.to_owned()),
    );
    app.take_effects();
    app
}

#[test]
fn settings_is_listed_working_and_opens_from_its_row() {
    let mut app = signed_in();
    let Some(row) = app.destinations().into_iter().find(|d| d.id == SETTINGS_ID) else {
        panic!("a signed-in window lists no Settings");
    };
    assert!(row.unavailable.is_none());
    assert!(!row.selected);
    intents::frame(
        &mut app,
        FrameIntent::OpenDestination(SETTINGS_ID.to_owned()),
    );
    assert!(app.settings_open());
    assert!(app.settings.section.is_none());
    assert!(app.settings_row().selected);
    intents::frame(&mut app, FrameIntent::OpenHome);
    assert!(!app.settings_open());
}

#[test]
fn the_instance_button_opens_the_account_and_sign_out_reaches_the_accounts() {
    let mut app = signed_in();
    intents::frame(&mut app, FrameIntent::OpenInstance);
    assert_eq!(app.page, Page::Destination(SETTINGS_ID.to_owned()));
    assert_eq!(app.settings.section, Some(SettingsSection::Account));
    assert!(matches!(&app.take_effects()[..], [Effect::Rules(_)]));
    assert_eq!(app.account_facts().host, "https://acme.example");
    apply(&mut app, SettingsIntent::SignOut);
    assert!(matches!(&app.take_effects()[..], [Effect::SignOut(id)] if id.as_str() == "acct-1"));
    app.on(Event::SignedOut(Err(failed(
        "the credential store is locked",
    ))));
    assert!(
        app.settings
            .failure
            .as_deref()
            .is_some_and(|c| c.contains("locked"))
    );
    apply(&mut app, SettingsIntent::RetryLoad);
    assert!(app.settings.failure.is_none());
    app.on(Event::SignedOut(Ok(())));
    app.on(Event::Accounts(account(AccountStatus::SignedOut)));
    assert!(app.gate.is_some());
}

#[test]
fn a_chosen_scheme_is_drawn_at_once_written_and_read_back() {
    let mut app = opened();
    assert!(!app.dark(false));
    assert!(app.dark(true));
    apply(&mut app, SettingsIntent::SetTheme(ThemeChoice::Dark));
    assert!(app.dark(false));
    assert_eq!(app.settings.saves.get(SCHEME_KEY), SaveState::Saving);
    assert!(
        matches!(&app.take_effects()[..], [Effect::SavePrefs(p)] if p.scheme == SavedScheme::Dark)
    );
    app.on(Event::PrefsSaved(Ok(())));
    assert_eq!(app.settings.saves.get(SCHEME_KEY), SaveState::Saved);
    let again = LiveApp::new(Start {
        accounts: account(AccountStatus::SignedIn),
        prefs: app.prefs(),
        ..Start::default()
    });
    assert_eq!(again.settings.theme, ThemeChoice::Dark);
    assert!(again.dark(false));
}

#[test]
fn a_scheme_that_could_not_be_written_goes_back_with_its_cause() {
    let mut app = opened();
    apply(&mut app, SettingsIntent::SetTheme(ThemeChoice::Light));
    assert!(!app.dark(true));
    app.take_effects();
    app.on(Event::PrefsSaved(Err(failed("the disk is full"))));
    assert_eq!(app.settings.theme, ThemeChoice::System);
    assert!(
        matches!(app.settings.saves.get(SCHEME_KEY), SaveState::Refused { cause } if cause.contains("full"))
    );
    // Why: choosing the scheme already drawn writes nothing.
    apply(&mut app, SettingsIntent::SetTheme(ThemeChoice::System));
    assert!(
        app.take_effects()
            .iter()
            .all(|e| !matches!(e, Effect::SavePrefs(_)))
    );
}

#[test]
fn the_scheme_is_written_in_words_and_an_older_file_reads_as_system() {
    assert_eq!(Prefs::default().scheme, SavedScheme::System);
    assert_eq!(
        serde_json::to_value(SavedScheme::Dark).ok(),
        Some(serde_json::json!("dark"))
    );
    let older: Prefs = serde_json::from_str(r#"{"window":null,"project":null,"model":null}"#)
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(older.scheme, SavedScheme::System);
}

#[test]
fn the_default_model_is_the_one_sends_go_to() {
    let mut app = opened();
    apply(
        &mut app,
        SettingsIntent::SetDefaultModel(RowRef("claude-haiku".to_owned())),
    );
    assert_eq!(app.model.as_deref(), Some("claude-haiku"));
    assert_eq!(app.recent_models, vec!["claude-haiku".to_owned()]);
}

#[test]
fn what_this_window_cannot_change_is_refused_with_its_cause() {
    let mut app = opened();
    let other = Embedded::ALL.into_iter().find(|b| *b != installed_brand());
    if let Some(other) = other {
        apply(&mut app, SettingsIntent::SetBrand(other));
        assert_eq!(
            app.settings.saves.get(BRAND_KEY),
            SaveState::Refused {
                cause: BRAND_FIXED.to_owned()
            }
        );
    }
    apply(&mut app, SettingsIntent::SetBrand(installed_brand()));
    assert_eq!(app.settings.saves.get(BRAND_KEY), SaveState::Saved);
    assert_eq!(app.take_effects().len(), 0);
}

#[test]
fn the_window_offers_every_section_and_no_brand_chooser() {
    assert_eq!(OFFERS.sections, &SettingsSection::ALL);
    const { assert!(!OFFERS.brand, "the brand is fixed for the process") };
}

#[test]
fn about_names_the_build_and_the_core_and_copies_them() {
    let about = about_facts();
    assert_eq!(
        about.version,
        systemprompt_harness_brand::identity().version()
    );
    assert!(
        !about.core.is_empty() && !about.core.contains('/'),
        "{}",
        about.core
    );
    assert!(about.build.contains(std::env::consts::OS));
    let mut app = opened();
    apply(&mut app, SettingsIntent::CopyDiagnostics);
    let effects = app.take_effects();
    let [Effect::Copy(text)] = &effects[..] else {
        panic!("Copy diagnostics queued {effects:?}");
    };
    for fact in [&about.version, &about.core, &about.build] {
        assert!(text.contains(fact.as_str()), "{text}");
    }
    assert!(text.contains("https://acme.example"), "{text}");
}

#[test]
fn back_leaves_a_section_at_compact_and_settings_elsewhere() {
    let mut app = opened();
    app.window.frame.width = 360.0;
    apply(
        &mut app,
        SettingsIntent::OpenSection(SettingsSection::About),
    );
    apply(&mut app, SettingsIntent::Back);
    assert!(app.settings_open());
    assert!(app.settings.section.is_none());
    app.window.frame.width = 1280.0;
    apply(
        &mut app,
        SettingsIntent::OpenSection(SettingsSection::About),
    );
    apply(&mut app, SettingsIntent::Back);
    assert_eq!(app.page, Page::Home);
}
