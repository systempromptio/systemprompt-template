//! NF-40, a reading measure: at Regular and Wide no line of text inside
//! the element keyed `reading` is wider than the widest timeline column,
//! and the column is centred in what holds it, to within a point.

use super::TOLERANCE;
use crate::capture::Capture;
use crate::cell::COMPACT;
use crate::drawn::{name, within};
use crate::error::RuleViolation;

// Why: ui-views' widest timeline column (`frame::WIDE_COLUMN`); the tour
// does not depend on the views, so the figure is named here and follows it.
const WIDE_COLUMN: f32 = 1040.0;
const READING: &str = "reading";
const CENTRED: f32 = 1.0;

pub(super) fn check(got: &Capture) -> Result<(), RuleViolation> {
    if got.viewport == COMPACT {
        return Ok(());
    }
    let all = &got.drawn;
    let Some(column) = all.iter().position(|d| d.key.as_deref() == Some(READING)) else {
        return Ok(());
    };
    let wide = all.iter().enumerate().find(|&(i, d)| {
        d.text.is_some() && within(all, i, column) && d.rect[2] > WIDE_COLUMN + TOLERANCE
    });
    if let Some((_, d)) = wide {
        return Err(RuleViolation::new(format!(
            "the line {:?} is {} points wide in the reading column, past its {WIDE_COLUMN}",
            name(d),
            d.rect[2]
        )));
    }
    let Some(outer) = all[column].parent.map(|p| all[p].rect) else {
        return Ok(());
    };
    let [x, _, w, _] = all[column].rect;
    let left = x - outer[0];
    let outer_right = outer[0] + outer[2];
    let right = outer_right - (x + w);
    if (left - right).abs() > CENTRED + TOLERANCE {
        return Err(RuleViolation::new(format!(
            "the reading column sits {left} points in from the left and {right} from the right"
        )));
    }
    Ok(())
}
