//! The preferences.

use systemprompt_harness::client::preferences::ThemeChoice;
use systemprompt_mobile::PreferencesSnapshot;

use systemprompt_ui_components::locale::Locale;

use super::words::phase;
use crate::model::{PreferencesModel, ThemeWord};

#[must_use]
pub fn preferences(locale: Locale, snapshot: &PreferencesSnapshot) -> PreferencesModel {
    PreferencesModel {
        phase: phase(locale, &snapshot.phase),
        theme: match snapshot.settings.theme {
            ThemeChoice::System => ThemeWord::System,
            ThemeChoice::Light => ThemeWord::Light,
            ThemeChoice::Dark => ThemeWord::Dark,
        },
        notifications: snapshot.settings.notifications,
        instance: snapshot.support.instance.clone(),
        version: snapshot.support.harness_version.clone(),
        build: snapshot.support.build.clone(),
        core_version: snapshot.support.core_version.clone(),
        save_failed: snapshot.save_failed,
        signing_out: snapshot.signing_out,
    }
}
