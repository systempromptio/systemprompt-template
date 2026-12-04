//! N9, a tool's density by size class (section 6 item 7). At Regular and
//! Wide every pressable row or control and every bar is at most 36 points
//! tall, so nothing on a pointer is forced to the touch minimum; the model
//! picker's rows are 40, and a list row that carries a title line and a
//! meta line (Brain, Governance, Inbox) is at most 68; any other pressable
//! row that draws a second line of text is at most 44. At Compact every focus
//! stop is at least 44 points wide and tall, as the `min_size` expectation rule
//! reads it, but for a link in prose and a text field, whose height follows
//! what is typed (rune-kit's `TextArea` input, request R6).

use super::TOLERANCE;
use super::chrome::HEADERS;
use crate::capture::Capture;
use crate::cell::COMPACT;
use crate::drawn::{Drawn, name};
use crate::error::RuleViolation;

const POINTER_MAX: f32 = 36.0;
// Why: the model picker's rows, keyed `picker-option-<id>` (ui-views
// pickers/row.rs `option_key` over `PICKER_KEY`), are Fluent's 40 pt
// list rows.
const PICKER_ROW: &str = "picker-option-";
const PICKER_ROW_MAX: f32 = 40.0;
// Why: decided 2026-12-01 (F-D31): a pressable list row with a title line
// and a meta line may be 68 pt on a pointer; only these rows, and only when
// two text lines are drawn in them, so a one-line row stays at 36. A
// request option with a description (`option-<call>-<id>`) is one such row.
const TWO_LINE_ROWS: &[&str] = &[
    "fact-",
    "proposal-",
    "rule-",
    "decision-",
    "notice-",
    "option-",
];
const TWO_LINE_MAX: f32 = 68.0;
// Why: decided 2026-12-04 (round 3, owner sign-off pending): a pressable
// row that draws a second text line under its first is its own kind on a
// pointer, at most 44 pt; a bar stays at 36 whatever it draws.
const SUBTITLED_MAX: f32 = 44.0;
const TOUCH_MIN: f32 = 44.0;
// Why: what a pointer presses as one row or control; text fields are left
// out, since the composer grows with what is typed.
const PRESSABLE: &[&str] = &[
    "button", "link", "listitem", "row", "option", "treeitem", "tab", "menuitem", "checkbox",
    "switch", "radio", "combobox",
];
const BARS: &[&str] = &["banner", "toolbar"];

pub(super) fn limit(all: &[Drawn], at: usize) -> f32 {
    let key = all[at].key.as_deref().unwrap_or_default();
    if key.starts_with(PICKER_ROW) {
        PICKER_ROW_MAX
    } else if TWO_LINE_ROWS.iter().any(|p| key.starts_with(p)) && tops(all, at) >= 2 {
        TWO_LINE_MAX
    } else if !BARS.contains(&all[at].role.as_str()) && lines(all, at) >= 2 {
        SUBTITLED_MAX
    } else {
        POINTER_MAX
    }
}

const fn within(all: &[Drawn], mut i: usize, at: usize) -> bool {
    while let Some(p) = all[i].parent {
        if p == at {
            return true;
        }
        i = p;
    }
    false
}

// Why: the distinct text tops drawn inside a row, the F-D31 reading.
fn tops(all: &[Drawn], at: usize) -> usize {
    let mut tops: Vec<f32> = all
        .iter()
        .enumerate()
        .filter(|(i, d)| d.text.is_some() && within(all, *i, at))
        .map(|(_, d)| d.rect[1])
        .collect();
    tops.sort_by(f32::total_cmp);
    tops.dedup_by(|a, b| (*a - *b).abs() <= TOLERANCE);
    tops.len()
}

// Why: the text lines drawn inside a row, as the most texts stacked with
// no vertical overlap: a chip beside a title is not a second line, nor is
// a leading mark centred across both.
fn lines(all: &[Drawn], at: usize) -> usize {
    let mut spans: Vec<(f32, f32)> = all
        .iter()
        .enumerate()
        .filter(|(i, d)| d.text.is_some() && within(all, *i, at))
        .map(|(_, d)| (d.rect[1], d.rect[1] + d.rect[3]))
        .collect();
    spans.sort_by(|a, b| a.1.total_cmp(&b.1));
    let mut count = 0;
    let mut bottom = f32::NEG_INFINITY;
    for (top, end) in spans {
        if top >= bottom - TOLERANCE {
            count += 1;
            bottom = end;
        }
    }
    count
}

pub(super) fn check(got: &Capture) -> Result<(), RuleViolation> {
    if got.viewport == COMPACT {
        return crate::rules::touch_minimum(got, TOUCH_MIN);
    }
    let all = &got.drawn;
    let tall = all.iter().enumerate().find(|(i, d)| {
        let pressable = d.focusable && PRESSABLE.contains(&d.role.as_str());
        let bar = BARS.contains(&d.role.as_str())
            || d.key.as_deref().is_some_and(|k| HEADERS.contains(&k));
        (pressable || bar) && d.rect[3] > limit(all, *i) + TOLERANCE
    });
    tall.map_or(Ok(()), |(i, d)| {
        Err(RuleViolation::new(format!(
            "the {} {:?} is {} points tall on a pointer size class, expected at most {}",
            d.role,
            name(d),
            d.rect[3],
            limit(all, i)
        )))
    })
}
