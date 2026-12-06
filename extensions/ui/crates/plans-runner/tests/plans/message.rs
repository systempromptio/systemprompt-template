use std::collections::BTreeMap;

use systemprompt_plans_runner::message::{CATALOGUE, english, message_code, missing};
use systemprompt_plans_runner::reason::{Reason, code};

const WRITTEN: &[&str] = &[
    code::PLAIN,
    code::SESSION_FAILED,
    code::NO_REASON,
    code::CHECK_FAILED,
    code::NO_TESTS,
    code::COUNT_UNKNOWN,
    code::FEWER,
    code::NO_COMMAND,
    code::TIMEOUT,
    code::NO_CHECK,
    code::NOTHING_TO_RUN,
    code::NOT_PLAN_FOLDER,
    code::LOG,
    code::COULD_NOT_START,
    code::TIMED_OUT,
    code::NOT_FOUND,
    code::NOT_EXECUTABLE,
    code::NO_RESULT,
    code::JUDGE_FAILED,
    code::NO_VERDICT,
    code::UNAPPROVED,
    code::WITHHELD,
    code::NO_ENGINE,
    code::MODE_UNAVAILABLE,
    code::START_FAILED,
    code::STORE,
    code::NOT_ACTIVATED,
    code::CLOSED,
    code::LEFT_RUNNING,
    code::RUNS_UNREADABLE,
];

fn filled(names: &[&str]) -> BTreeMap<String, String> {
    names
        .iter()
        .map(|name| ((*name).to_owned(), format!("<{name}>")))
        .collect()
}

#[test]
fn every_code_the_runner_writes_is_in_the_catalogue_once() {
    for written in WRITTEN {
        assert_eq!(
            CATALOGUE
                .iter()
                .filter(|entry| entry.code == *written)
                .count(),
            1,
            "{written}"
        );
    }
    assert_eq!(CATALOGUE.len(), WRITTEN.len());
}

#[test]
fn every_code_has_an_english_sentence_naming_each_of_its_values() {
    for entry in CATALOGUE {
        let values = filled(entry.values);
        let text = english(entry.code, &values, None)
            .unwrap_or_else(|| panic!("{} has no sentence", entry.code));
        assert!(!text.is_empty(), "{}", entry.code);
        for name in entry.values {
            assert!(
                text.contains(&format!("<{name}>")),
                "{} leaves out {name}",
                entry.code
            );
        }
    }
}

#[test]
fn a_message_lacking_a_value_or_of_an_unknown_code_has_no_sentence() {
    let none = BTreeMap::new();
    assert_eq!(missing(code::FEWER, &none), vec!["count", "expect"]);
    assert_eq!(english(code::FEWER, &none, None), None);
    assert!(message_code("fromANewerBuild").is_none());
    assert_eq!(missing("fromANewerBuild", &none), Vec::<&str>::new());
    assert_eq!(english("fromANewerBuild", &none, None), None);
}

#[test]
fn the_activity_keeps_the_code_its_values_and_the_english_of_it_and_its_cause() {
    let reason = Reason::code(code::CHECK_FAILED)
        .with("round", &2)
        .with("rounds", &3)
        .caused(
            Reason::code(code::FEWER)
                .with("count", &4)
                .with("expect", &9),
        );
    let message = reason.activity();
    assert_eq!(message.code, code::CHECK_FAILED);
    assert_eq!(message.values.get("round").map(String::as_str), Some("2"));
    assert_eq!(
        message.text,
        "the check failed in round 2 of 3: the check ran 4 tests, fewer than the 9 expected"
    );
    let cause = message.cause.unwrap_or_else(|| panic!("the cause is kept"));
    assert_eq!(cause.code, code::FEWER);
    assert_eq!(
        cause.text,
        "the check ran 4 tests, fewer than the 9 expected"
    );
}

#[test]
fn an_unknown_code_keeps_its_code_and_values_as_its_text() {
    let reason = Reason::code("fromANewerBuild").with("phase", &1);
    assert_eq!(reason.activity().text, "fromANewerBuild (phase=1)");
}
