//! How many tests a check ran, from the end of its log, and why a passing
//! check must not close its phase: it ran none, or fewer than the phase's
//! `verify.expect`, or `expect` is set and the log does not say.

use regex::Regex;

use crate::reason::{Reason, code};

fn matches(pattern: &str, text: &str) -> Vec<String> {
    Regex::new(pattern).map_or_else(
        |_bad| Vec::new(),
        |regex| {
            regex
                .find_iter(text)
                .map(|found| found.as_str().to_owned())
                .collect()
        },
    )
}

fn groups(pattern: &str, text: &str) -> Vec<String> {
    Regex::new(pattern).map_or_else(
        |_bad| Vec::new(),
        |regex| {
            regex
                .captures_iter(text)
                .filter_map(|caps| caps.get(1).map(|found| found.as_str().to_owned()))
                .collect()
        },
    )
}

fn numbers(pattern: &str, text: &str) -> Vec<u64> {
    groups(pattern, text)
        .iter()
        .filter_map(|found| found.parse().ok())
        .collect()
}

fn number(text: &str, word: &str) -> u64 {
    numbers(&format!(r"\b(\d+) {word}\b"), text)
        .first()
        .copied()
        .unwrap_or(0)
}

pub fn counted(input: &str) -> Option<u64> {
    let tail = Regex::new(r"\x1b\[[0-9;]*m").map_or_else(
        |_bad| input.to_owned(),
        |ansi| ansi.replace_all(input, "").into_owned(),
    );
    let mut counts: Vec<u64> = Vec::new();
    let bun_ran = numbers(r"\bRan (\d+) tests? across\b", &tail);
    if bun_ran.is_empty() {
        counts.extend(numbers(r"(?m)^\s*(\d+) (?:pass|fail)\s*$", &tail));
    }
    counts.extend(bun_ran);
    counts.extend(numbers(r"\bRan (\d+) tests? in\b", &tail));
    let pytest = r"(?m)^.*\b(?:\d+ (?:passed|failed|errors?|skipped|deselected|xfailed|xpassed|warnings?)|no tests ran)\b.* in \d+(?:\.\d+)?s\b.*$";
    for line in matches(pytest, &tail) {
        let ran: u64 = ["passed", "failed", "errors?", "xfailed", "xpassed"]
            .iter()
            .map(|word| number(&line, word))
            .sum();
        counts.push(ran);
    }
    for line in matches(r"(?m)^\s*Tests:.*$", &tail) {
        if let Some(total) = numbers(r"\b(\d+) total\b", &line).first() {
            let skipped = number(&line, "skipped") + number(&line, "todo");
            counts.push(total.saturating_sub(skipped));
        }
    }
    for inner in groups(r"(?m)^\s*Tests\s+(.*)\(\d+\)\s*$", &tail) {
        counts.push(number(&inner, "passed") + number(&inner, "failed"));
    }
    counts.extend(numbers(r"(?m)^\s*(\d+) (?:passing|failing)\b", &tail));
    counts.extend(numbers(
        r"(?m)^\s*(\d+) (?:passed|failed|flaky)(?: \([^)]*\))?\s*$",
        &tail,
    ));
    let none = r"(?i)did not match any test files|no tests? (?:ran|found)|no test files found|collected 0 items";
    counts.extend(matches(none, &tail).iter().map(|_found| 0));
    if counts.is_empty() {
        return None;
    }
    Some(counts.iter().sum())
}

pub fn short(tail: &str, expect: Option<u64>) -> Option<Reason> {
    let count = counted(tail);
    if count == Some(0) {
        return Some(Reason::code(code::NO_TESTS));
    }
    let expect = expect?;
    match count {
        None => Some(Reason::code(code::COUNT_UNKNOWN).with("expect", &expect)),
        Some(count) if count < expect => Some(
            Reason::code(code::FEWER)
                .with("count", &count)
                .with("expect", &expect),
        ),
        Some(_) => None,
    }
}
