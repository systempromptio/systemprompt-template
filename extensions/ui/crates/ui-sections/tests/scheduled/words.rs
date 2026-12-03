// The section's own words: every language answers every key.

use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_components::locale::parity::assert_parity;
use systemprompt_ui_sections::scheduled::{Capability, ScheduledProblem, ScheduledSay};

#[test]
fn every_language_answers_every_key_with_the_same_placeholders() {
    assert_parity::<ScheduledSay>();
}

#[test]
fn a_withheld_capability_is_named_in_the_reason() {
    let problem = ScheduledProblem::Withheld {
        capability: Capability::Credentials,
    };
    assert_eq!(
        problem.text(Locale::En),
        "Managing credentials is not available on this device yet."
    );
    assert!(!problem.text(Locale::Nl).contains("{{"));
}
