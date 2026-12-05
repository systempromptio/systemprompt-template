// The section's own words: every language answers every key.

use systemprompt_ui_components::locale::parity::assert_parity;
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_sections::artifact::{ArtifactProblem, ArtifactSay};

#[test]
fn every_language_answers_every_key_with_the_same_placeholders() {
    assert_parity::<ArtifactSay>();
}

#[test]
fn the_count_names_its_number_in_every_language() {
    for locale in [Locale::En, Locale::Es, Locale::Fr, Locale::Nl] {
        let said = ArtifactSay::Count.say(locale, &[("n", "4")]);
        assert!(said.contains('4') && !said.contains("{{"), "{said}");
        assert!(!ArtifactProblem::Withheld.say().text(locale).is_empty());
    }
}
