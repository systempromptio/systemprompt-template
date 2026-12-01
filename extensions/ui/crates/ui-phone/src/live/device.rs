//! The device services the core asks for, over the host's
//! [`DevicePlatform`]: the browser sheet (opening the sign-in address) and
//! the store the preferences are kept in (the host's secure storage).

use std::sync::Arc;

use systemprompt_harness::client::preferences::{Settings, ThemeChoice};
use systemprompt_mobile::{BrowserLauncher, SettingsStore, SettingsStoreError};

use crate::platform::DevicePlatform;

// Why: the key the last instance address is kept under, for a restore.
pub(crate) const INSTANCE_KEY: &str = "systemprompt.instance";
const SETTINGS_KEY: &str = "systemprompt.settings";

pub(crate) struct Browser(pub(crate) Arc<dyn DevicePlatform>);

impl BrowserLauncher for Browser {
    fn open(&self, url: String) {
        self.0.open_url(&url);
    }
}

pub(crate) struct Kept(pub(crate) Arc<dyn DevicePlatform>);

const fn theme_word(theme: &ThemeChoice) -> &'static str {
    match theme {
        ThemeChoice::System => "system",
        ThemeChoice::Light => "light",
        ThemeChoice::Dark => "dark",
    }
}

fn theme_of(word: &str) -> Option<ThemeChoice> {
    match word {
        "system" => Some(ThemeChoice::System),
        "light" => Some(ThemeChoice::Light),
        "dark" => Some(ThemeChoice::Dark),
        _ => None,
    }
}

impl SettingsStore for Kept {
    fn load(&self) -> Option<Settings> {
        let kept = self.0.read_secret(SETTINGS_KEY)?;
        let (theme, notifications) = kept.split_once(';')?;
        Some(Settings {
            theme: theme_of(theme)?,
            notifications: notifications == "1",
        })
    }

    fn save(&self, settings: Settings) -> Result<(), SettingsStoreError> {
        let value = format!(
            "{};{}",
            theme_word(&settings.theme),
            u8::from(settings.notifications)
        );
        if self.0.write_secret(SETTINGS_KEY, &value) {
            Ok(())
        } else {
            Err(SettingsStoreError::Unwritable)
        }
    }
}
