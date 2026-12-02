//! N9, a tool's density by size class (section 6 item 7). At Regular and
//! Wide every pressable row or control and every bar is at most 36 points
//! tall, so nothing on a pointer is forced to the touch minimum; the model
//! picker's rows alone are 40. At Compact every focus stop is at least 44
//! points wide and tall, as the `min_size` expectation rule reads it, but
//! for a link in prose and a text field, whose height follows what is typed
//! (rune-kit's `TextArea` input, request R6).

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
const TOUCH_MIN: f32 = 44.0;
// Why: what a pointer presses as one row or control; text fields are left
// out, since the composer grows with what is typed.
const PRESSABLE: &[&str] = &[
    "button", "link", "listitem", "row", "option", "treeitem", "tab", "menuitem", "checkbox",
    "switch", "radio", "combobox",
];
const BARS: &[&str] = &["banner", "toolbar"];

pub(super) fn limit(d: &Drawn) -> f32 {
    if d.key.as_deref().is_some_and(|k| k.starts_with(PICKER_ROW)) {
        PICKER_ROW_MAX
    } else {
        POINTER_MAX
    }
}

pub(super) fn check(got: &Capture) -> Result<(), RuleViolation> {
    if got.viewport == COMPACT {
        return crate::rules::touch_minimum(got, TOUCH_MIN);
    }
    let tall = got.drawn.iter().find(|d| {
        let pressable = d.focusable && PRESSABLE.contains(&d.role.as_str());
        let bar = BARS.contains(&d.role.as_str())
            || d.key.as_deref().is_some_and(|k| HEADERS.contains(&k));
        (pressable || bar) && d.rect[3] > limit(d) + TOLERANCE
    });
    tall.map_or(Ok(()), |d| {
        Err(RuleViolation::new(format!(
            "the {} {:?} is {} points tall on a pointer size class, expected at most {}",
            d.role,
            name(d),
            d.rect[3],
            limit(d)
        )))
    })
}
