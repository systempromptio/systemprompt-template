//! The plan message-code catalogue.
//!
//! Every code the runner writes into a plan's activity, the names of the
//! values each one needs, and the English kept as its reserve `text` (what
//! the log and a client that does not know the code show). A client says a
//! message in the person's language from its code and values; a new code is
//! a new line in [`CATALOGUE`], and the catalogue tests fail until it has
//! its values and its sentence.

use std::collections::BTreeMap;

use crate::reason::code;

/// One code of the catalogue and the values a message of it must carry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MessageCode {
    pub code: &'static str,
    pub values: &'static [&'static str],
}

const fn entry(code: &'static str, values: &'static [&'static str]) -> MessageCode {
    MessageCode { code, values }
}

pub const CATALOGUE: &[MessageCode] = &[
    entry(code::PLAIN, &["text"]),
    entry(code::SESSION_FAILED, &[]),
    entry(code::NO_REASON, &[]),
    entry(code::CHECK_FAILED, &[]),
    entry(code::NO_TESTS, &[]),
    entry(code::COUNT_UNKNOWN, &["expect"]),
    entry(code::FEWER, &["count", "expect"]),
    entry(code::NO_COMMAND, &["phase"]),
    entry(code::TIMEOUT, &["phase", "timeout", "max"]),
    entry(code::NO_CHECK, &[]),
    entry(code::NOTHING_TO_RUN, &[]),
    entry(code::NOT_PLAN_FOLDER, &["dir"]),
    entry(code::LOG, &["file"]),
    entry(code::COULD_NOT_START, &["error"]),
    entry(code::TIMED_OUT, &["seconds"]),
    entry(code::NOT_FOUND, &["code"]),
    entry(code::NOT_EXECUTABLE, &["code"]),
    entry(code::NO_RESULT, &[]),
    entry(code::JUDGE_FAILED, &["detail"]),
    entry(code::NO_VERDICT, &[]),
    entry(code::UNAPPROVED, &["phase"]),
    entry(code::WITHHELD, &[]),
    entry(code::NO_ENGINE, &[]),
    entry(code::MODE_UNAVAILABLE, &[]),
    entry(code::START_FAILED, &[]),
    entry(code::STORE, &["kind"]),
    entry(code::NOT_ACTIVATED, &[]),
    entry(code::CLOSED, &[]),
    entry(code::LEFT_RUNNING, &["count"]),
    entry(code::RUNS_UNREADABLE, &["kind"]),
];

#[must_use]
pub fn message_code(code: &str) -> Option<&'static MessageCode> {
    CATALOGUE.iter().find(|entry| entry.code == code)
}

// Why: the values a message of a known code lacks; an unknown code lacks
// nothing, since its text is all a reader shows.
#[must_use]
pub fn missing(code: &str, values: &BTreeMap<String, String>) -> Vec<&'static str> {
    message_code(code).map_or_else(Vec::new, |entry| {
        entry
            .values
            .iter()
            .copied()
            .filter(|name| !values.contains_key(*name))
            .collect()
    })
}

// Why: the English of a known code with its values and the text of its
// cause; None for a code the catalogue does not hold or a value it lacks.
#[must_use]
pub fn english(
    code: &str,
    values: &BTreeMap<String, String>,
    cause: Option<&str>,
) -> Option<String> {
    if !missing(code, values).is_empty() {
        return None;
    }
    let v = |name: &str| values.get(name).map_or("", String::as_str);
    let with_cause = |own: String| match cause {
        Some(cause) if !cause.is_empty() => format!("{own}: {cause}"),
        _ => own,
    };
    let text = match code {
        code::PLAIN => v("text").to_owned(),
        code::SESSION_FAILED => with_cause("the phase session failed".to_owned()),
        code::NO_REASON => "no reason given".to_owned(),
        code::CHECK_FAILED => with_cause(check_failed(values)),
        code::NO_TESTS => "the check ran no tests".to_owned(),
        code::COUNT_UNKNOWN => format!(
            "could not tell how many tests the check ran (expected at least {})",
            v("expect")
        ),
        code::FEWER => format!(
            "the check ran {} tests, fewer than the {} expected",
            v("count"),
            v("expect")
        ),
        code::NO_COMMAND => format!("phase {} has a command check with no command", v("phase")),
        code::TIMEOUT => format!(
            "phase {} has a timeout of {}s: it must be more than 0 and at most {}",
            v("phase"),
            v("timeout"),
            v("max")
        ),
        code::NO_CHECK => "the phase has no check".to_owned(),
        code::NOTHING_TO_RUN => "the check has nothing to run".to_owned(),
        code::NOT_PLAN_FOLDER => format!("not a plan folder: {}", v("dir")),
        code::LOG => format!("the log could not be opened: {}", v("file")),
        code::COULD_NOT_START => format!("the check could not start: {}", v("error")),
        code::TIMED_OUT => format!("the check timed out after {}s", v("seconds")),
        code::NOT_FOUND => format!(
            "the check could not run: exit {} (command not found)",
            v("code")
        ),
        code::NOT_EXECUTABLE => format!(
            "the check could not run: exit {} (not executable)",
            v("code")
        ),
        code::NO_RESULT => "the phase wrote no result.md".to_owned(),
        code::JUDGE_FAILED => format!("the judge could not answer: {}", v("detail")),
        code::NO_VERDICT => "the judge gave no verdict".to_owned(),
        code::UNAPPROVED => format!(
            "the check of phase {} is not the one a person approved: it needs their OK again",
            v("phase")
        ),
        code::WITHHELD => "the place is withheld".to_owned(),
        code::NO_ENGINE => "no engine runs this device's sessions yet".to_owned(),
        code::MODE_UNAVAILABLE => "the instance does not offer this place".to_owned(),
        code::START_FAILED => with_cause("the phase session could not start".to_owned()),
        code::STORE => format!("the plan files could not be read ({})", v("kind")),
        code::NOT_ACTIVATED => "the plan is not active".to_owned(),
        code::CLOSED => "the runner is not running".to_owned(),
        code::LEFT_RUNNING => format!(
            "{} checks from the last run could not be verified and may still be running",
            v("count")
        ),
        code::RUNS_UNREADABLE => format!(
            "the runs file could not be read ({}); it was set aside and no run resumed",
            v("kind")
        ),
        _ => return None,
    };
    Some(text)
}

// Why: the check's failure names the round when the machine counted rounds
// and the exit code when the check ran a command.
fn check_failed(values: &BTreeMap<String, String>) -> String {
    let given = |name: &str| values.get(name).filter(|value| !value.is_empty());
    match (given("round"), given("rounds"), given("exit")) {
        (Some(round), Some(rounds), _) => {
            format!("the check failed in round {round} of {rounds}")
        },
        (_, _, Some(exit)) => format!("the check failed: exit {exit}"),
        _ => "the check failed".to_owned(),
    }
}
