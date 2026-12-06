//! How far a plan has come and how a phase reads in numbers: the progress
//! over its phases, a result's excerpt without the runner's Blocked
//! section, how long a phase took and the round it is in.

use systemprompt_ui_components::chip::ChipTone;
use systemprompt_ui_components::locale::{Catalogue, Locale};

use super::PlanStepStatus;
use super::look::status_tone;
use super::words::PlanWords as W;

// Why: the line the runner writes before its `## Blocked` section of
// `result.md`; the reason is said above the result in the window's words.
const BLOCKED_MARK: &str = "<!-- dynwork:blocked -->";
// Why: a long result shows its first lines and at most this many
// characters, since a paragraph is one long line.
const SHORT_LINES: usize = 4;
const SHORT_CHARS: usize = 400;

/// The phases done out of those to do, and one segment per phase.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlanProgress {
    pub done: u32,
    pub total: u32,
    pub cancelled: u32,
    pub skipped: u32,
    pub percent: u32,
    pub segments: Vec<(PlanStepStatus, ChipTone)>,
}

fn count(statuses: &[PlanStepStatus], status: PlanStepStatus) -> u32 {
    u32::try_from(statuses.iter().filter(|s| **s == status).count()).unwrap_or(u32::MAX)
}

#[must_use]
pub fn progress_of(statuses: &[PlanStepStatus]) -> PlanProgress {
    let done = count(statuses, PlanStepStatus::Done);
    let cancelled = count(statuses, PlanStepStatus::Cancelled);
    let skipped = count(statuses, PlanStepStatus::Skipped);
    let all = u32::try_from(statuses.len()).unwrap_or(u32::MAX);
    let total = all.saturating_sub(cancelled).saturating_sub(skipped);
    let percent = (done.saturating_mul(100) + total / 2)
        .checked_div(total)
        .unwrap_or(0);
    PlanProgress {
        done,
        total,
        cancelled,
        skipped,
        percent,
        segments: statuses.iter().map(|s| (*s, status_tone(*s))).collect(),
    }
}

// Why: the count names the cancelled and skipped phases it leaves out, not
// a bare "0 of 0".
#[must_use]
pub fn progress_words(progress: &PlanProgress, l: Locale) -> String {
    let mut parts = vec![W::Phases.say(
        l,
        &[
            ("done", &progress.done.to_string()),
            ("total", &progress.total.to_string()),
        ],
    )];
    let left_out = [
        (
            progress.cancelled,
            W::ProgressCancelledOne,
            W::ProgressCancelled,
        ),
        (progress.skipped, W::ProgressSkippedOne, W::ProgressSkipped),
    ];
    for (n, one, many) in left_out {
        match n {
            0 => {},
            1 => parts.push(one.text(l).to_owned()),
            _ => parts.push(many.say(l, &[("count", &n.to_string())])),
        }
    }
    parts.join(", ")
}

/// A phase's result: the whole text, and its first lines when it is long.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlanExcerpt {
    pub whole: String,
    pub short: Option<String>,
}

fn without_blocked(body: &str) -> &str {
    let mark = format!("{BLOCKED_MARK}\n");
    let marked = if body.starts_with(&mark) {
        Some(0)
    } else {
        body.rfind(&format!("\n{mark}"))
    };
    if let Some(at) = marked {
        return &body[..at];
    }
    // Why: a result kept before the mark: its last section, only when it is
    // the runner's Blocked; one the agent wrote mid-text is its own.
    let legacy = body.rfind("\n## Blocked\n").filter(|at| {
        !body
            .get(at + 4..)
            .is_some_and(|rest| rest.contains("\n## "))
    });
    legacy.map_or(body, |at| &body[..at])
}

#[must_use]
pub fn excerpt_of(body: &str) -> PlanExcerpt {
    let whole = without_blocked(body).trim().to_owned();
    let lines: Vec<&str> = whole.split('\n').collect();
    if lines.len() <= SHORT_LINES && whole.chars().count() <= SHORT_CHARS {
        return PlanExcerpt { whole, short: None };
    }
    let head = lines[..SHORT_LINES.min(lines.len())].join("\n");
    let cut = if head.chars().count() <= SHORT_CHARS {
        head
    } else {
        let limit = head
            .char_indices()
            .nth(SHORT_CHARS)
            .map_or(head.len(), |(i, _)| i);
        let at = head[..limit]
            .rfind(' ')
            .filter(|space| *space > limit / 2)
            .unwrap_or(limit);
        format!("{}\u{2026}", &head[..at])
    };
    let fences = cut
        .lines()
        .filter(|line| line.trim_start().starts_with("```"))
        .count();
    // Why: a code block cut open is closed, or the rest would read as code.
    let short = if fences % 2 == 1 {
        format!("{cut}\n```")
    } else {
        cut
    };
    PlanExcerpt {
        whole,
        short: Some(short),
    }
}

// Why: only a phase whose run has ended says how long it took; one working
// again keeps the end of its last run until it ends.
#[must_use]
pub fn duration_words(status: PlanStepStatus, minutes: Option<u64>, l: Locale) -> Option<String> {
    use PlanStepStatus as P;
    if !matches!(status, P::Done | P::Blocked | P::Cancelled | P::Skipped) {
        return None;
    }
    let minutes = minutes?;
    Some(match minutes {
        0 => W::DurationShort.text(l).to_owned(),
        1..=59 => W::Minutes.say(l, &[("minutes", &minutes.to_string())]),
        _ => W::DurationHours.say(
            l,
            &[
                ("hours", &(minutes / 60).to_string()),
                ("minutes", &(minutes % 60).to_string()),
            ],
        ),
    })
}

// Why: the first round is not news; the round is said once there was
// another.
#[must_use]
pub fn round_words(round: Option<u32>, rounds: Option<u32>, l: Locale) -> Option<String> {
    let round = round.filter(|r| *r >= 2)?;
    Some(rounds.map_or_else(
        || W::Round.say(l, &[("round", &round.to_string())]),
        |rounds| {
            W::RoundOf.say(
                l,
                &[
                    ("round", &round.to_string()),
                    ("rounds", &rounds.to_string()),
                ],
            )
        },
    ))
}
