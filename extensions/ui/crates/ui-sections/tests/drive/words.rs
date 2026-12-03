// The Drive's own sentences: every key answered in every language, with
// the same placeholders.

use systemprompt_ui_components::locale::{Catalogue, Keys, Locale};
use systemprompt_ui_sections::drive::DriveSay;

fn placeholders(text: &str) -> Vec<&str> {
    let mut found: Vec<&str> = text
        .split("{{")
        .skip(1)
        .filter_map(|rest| rest.split_once("}}").map(|(name, _)| name))
        .collect();
    found.sort_unstable();
    found
}

#[test]
fn every_language_says_every_sentence_with_the_same_placeholders() {
    for key in DriveSay::ALL {
        let english = placeholders(key.text(Locale::En));
        for locale in [Locale::Es, Locale::Fr, Locale::Nl] {
            let said = key.text(locale);
            assert!(!said.is_empty(), "{key:?} is empty in {locale:?}");
            assert_eq!(placeholders(said), english, "{key:?} in {locale:?}");
        }
    }
}
