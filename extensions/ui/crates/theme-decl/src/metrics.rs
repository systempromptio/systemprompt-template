//! The range checks on the optional metrics: scales inside (0, 1], lengths
//! and times not negative, and a compact breakpoint below the wide one.
//!
//! Copyright (c) systemprompt.io — Business Source License 1.1.
//! See <https://systemprompt.io> for licensing details.

use crate::decl_scale::MetricsDecl;
use crate::error::{Field, Origin, ResolveError};
use crate::paint::check;

pub(crate) fn check_metrics(metrics: &MetricsDecl) -> Result<(), ResolveError> {
    let scales = [
        ("press_scale", metrics.press_scale),
        ("overlay_scale", metrics.overlay_scale),
    ];
    for (name, value) in scales {
        if let Some(value) = value {
            check(&Origin::Metric(name), Field::Ratio, value, |v| {
                v > 0.0 && v <= 1.0
            })?;
        }
    }
    let lengths = [
        ("overlay_travel", metrics.overlay_travel),
        ("backdrop_blur", metrics.backdrop_blur),
        ("hairline", metrics.hairline),
        ("sidebar_width", metrics.sidebar_width),
        ("reading_width", metrics.reading_width),
        ("compact_below", metrics.compact_below),
        ("wide_from", metrics.wide_from),
    ];
    for (name, value) in lengths {
        if let Some(value) = value {
            check(&Origin::Metric(name), Field::Length, value, |v| v >= 0.0)?;
        }
    }
    if let Some(ms) = metrics.toast_timeout_ms {
        check(
            &Origin::Metric("toast_timeout_ms"),
            Field::Duration,
            ms,
            |v| v > 0.0,
        )?;
    }
    if let (Some(compact), Some(wide)) = (metrics.compact_below, metrics.wide_from) {
        check(&Origin::Metric("wide_from"), Field::Length, wide, |v| {
            v > compact
        })?;
    }
    Ok(())
}
