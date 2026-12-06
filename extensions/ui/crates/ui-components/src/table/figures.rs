//! A column's width and how a figure is written in a data table.

use systemprompt_artifact_wire::Column;

use crate::size_class::SizeClass;
use crate::theme::Tokens;
use crate::theme::rune::TextStyle;
use crate::typography::TextRole;

// Why: OpenType tabular figures, so a column of figures lines up digit by
// digit.
const TABULAR: &str = "'tnum' 1";

// Why: a column's width is estimated from its longest text at about this
// share of the type size per character, then held between the two bounds
// so one long value neither squeezes nor stretches the table.
const ADVANCE: f32 = 0.6;
const COLUMN_MIN: f32 = 72.0;
const COLUMN_MAX: f32 = 320.0;

pub(super) fn width(t: &Tokens, column: &Column, rows: &[Vec<String>], at: usize) -> f32 {
    let longest = rows
        .iter()
        .filter_map(|r| r.get(at))
        .map(|v| v.chars().count())
        .chain(std::iter::once(column.label.chars().count()))
        .max()
        .unwrap_or(0);
    let size = TextRole::Body.style(t, SizeClass::Regular).size;
    let text = longest as f32 * size * ADVANCE;
    t.layout
        .space
        .sm
        .mul_add(2.0, text)
        .clamp(COLUMN_MIN, COLUMN_MAX)
}

#[must_use]
pub const fn tabular(style: TextStyle) -> TextStyle {
    TextStyle {
        features: TABULAR,
        ..style
    }
}

// Why: a figure as a reader expects it: whole numbers without a fraction,
// others to at most two places with trailing zeros dropped.
#[must_use]
pub fn figure(value: f64) -> String {
    if !value.is_finite() {
        return String::new();
    }
    if value.fract().abs() < f64::EPSILON && value.abs() < 1e15 {
        return format!("{value:.0}");
    }
    // Why: a half is rounded away from zero, as a person reads a figure;
    // the formatter alone rounds a half to even.
    let rounded = (value * 100.0).round() / 100.0;
    let fixed = format!("{rounded:.2}");
    fixed.trim_end_matches('0').trim_end_matches('.').to_owned()
}
