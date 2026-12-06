// The section's own words: every language answers every key.

use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_components::locale::parity::assert_parity;
use systemprompt_ui_sections::conversation::{
    ConversationCapability, ConversationProblem, ConversationSay,
};

#[test]
fn every_language_answers_every_key_with_the_same_placeholders() {
    assert_parity::<ConversationSay>();
}

#[test]
fn a_withheld_capability_is_named_in_every_language() {
    let problem = ConversationProblem::Withheld {
        capability: ConversationCapability::Revert,
    };
    assert_eq!(
        problem.text(Locale::En),
        "Going back to an earlier message is not available on this device."
    );
    for locale in [Locale::Es, Locale::Fr, Locale::Nl] {
        assert!(!problem.text(locale).contains("{{"));
    }
}
