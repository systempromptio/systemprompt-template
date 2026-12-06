// The section's own words: every language answers every key.

use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_components::locale::parity::assert_parity;
use systemprompt_ui_sections::scheduled::{
    InstanceFault, ScheduledCapability, ScheduledProblem, ScheduledSay,
};

#[test]
fn every_language_answers_every_key_with_the_same_placeholders() {
    assert_parity::<ScheduledSay>();
}

#[test]
fn a_withheld_capability_is_named_in_the_reason() {
    let problem = ScheduledProblem::Withheld {
        capability: ScheduledCapability::Credentials,
    };
    assert_eq!(
        problem.text(Locale::En),
        "Managing credentials is not available on this device yet."
    );
    assert!(!problem.text(Locale::Nl).contains("{{"));
}

#[test]
fn an_instances_fault_is_said_in_its_own_words_with_the_status_it_answered() {
    let network = ScheduledProblem::Instance(InstanceFault::Network);
    assert!(network.text(Locale::En).contains("could not be reached"));
    let status = ScheduledProblem::Instance(InstanceFault::Answer(Some(503)));
    for locale in [Locale::En, Locale::Es, Locale::Fr, Locale::Nl] {
        let said = status.text(locale);
        assert!(said.contains("503") && !said.contains("{{"), "{said}");
    }
    let unread = ScheduledProblem::Instance(InstanceFault::Answer(None));
    assert!(!unread.text(Locale::En).contains("{{"));
}
