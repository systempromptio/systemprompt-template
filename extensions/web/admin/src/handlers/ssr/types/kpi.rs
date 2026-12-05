//! The KPI tile every console page renders above its table.

use serde::Serialize;

#[cfg(feature = "gateway")]
use super::SparklineView;
#[cfg(feature = "agents")]
use super::sparkline_toned;

#[derive(Debug, Default, Serialize)]
pub(crate) struct KpiTile {
    pub label: &'static str,
    pub value: String,
    // Why: `note`, not `sub`: `sub` is a registered Handlebars helper, so
    // `this.sub` resolves to the helper rather than the field.
    pub note: String,
    pub tone: &'static str,
    pub icon: &'static str,
    pub hint: &'static str,
    #[cfg(feature = "gateway")]
    pub spark: Option<SparklineView>,
}

impl KpiTile {
    #[cfg(feature = "agents")]
    #[must_use]
    pub(crate) fn with_spark(mut self, values: &[i64]) -> Self {
        let title = format!("{} per bucket over the window", self.label);
        self.spark = Some(sparkline_toned(values, self.tone, title));
        self
    }
}
