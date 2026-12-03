// The section's own words: every language answers every key, and a reason
// names the device it is on.

use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_components::locale::parity::assert_parity;
use systemprompt_ui_sections::settings::{
    Device, SettingsCapability, SettingsProblem, SettingsSay, SettingsSection,
};

#[test]
fn every_language_answers_every_key_with_the_same_placeholders() {
    assert_parity::<SettingsSay>();
}

#[test]
fn a_reason_names_the_device_in_the_page_language() {
    let problem = SettingsProblem::Withheld {
        capability: SettingsCapability::AddInstance,
    };
    assert_eq!(
        problem.text(Locale::En, Device::PHONE),
        "Only one instance at a time is kept on this phone. Sign out, then sign in to the other instance."
    );
    assert!(
        problem
            .text(Locale::En, Device::DESKTOP)
            .contains("this window")
    );
    for locale in Locale::ALL {
        for device in [Device::PHONE, Device::DESKTOP] {
            let said = SettingsProblem::Offline.text(locale, device);
            assert!(!said.contains("{{"), "{said}");
            assert!(said.contains(device.name(locale)), "{said}");
        }
    }
}

#[test]
fn a_page_is_named_in_each_language() {
    assert_eq!(SettingsSection::Appearance.title_in(Locale::Nl), "Weergave");
    assert_eq!(SettingsSection::Account.title(), "Account and instance");
}
