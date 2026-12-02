//! The five totals above the entities table and the filter menus beside it.
//!
//! Split from [`super::entities`] so the table builder stays inside the line
//! budget; nothing here is more than counting.

use super::entities::EntitiesInput;
use crate::handlers::ssr::types::{KpiTile, SelectOption};
use crate::types::access_control::AccessDecision;

pub(super) fn kpis(input: &EntitiesInput<'_>, entities: usize) -> Vec<KpiTile> {
    let denies = input
        .rows
        .iter()
        .filter(|r| r.access == AccessDecision::Deny)
        .count();
    let drift_total = input.drift.map_or(0, |d| d.counts().total);
    vec![
        KpiTile {
            label: "Entities governed",
            value: entities.to_string(),
            note: format!("{} rules between them", input.rows.len()),
            tone: "accent",
            ..KpiTile::default()
        },
        KpiTile {
            label: "Open by default",
            value: input.open_entities.to_string(),
            note: "reached by everyone the rules do not refuse".to_owned(),
            tone: if input.open_entities > 0 {
                "warn"
            } else {
                "ok"
            },
            ..KpiTile::default()
        },
        KpiTile {
            label: "Denies",
            value: denies.to_string(),
            note: "a deny beats an allow in the same band".to_owned(),
            tone: if denies > 0 { "warn" } else { "ok" },
            ..KpiTile::default()
        },
        KpiTile {
            label: "Drift",
            value: drift_total.to_string(),
            note: if input.drift.is_some() {
                "differences between rules.yaml and this database".to_owned()
            } else {
                "the declaration could not be compared; see the notice above".to_owned()
            },
            tone: if drift_total > 0 || input.drift.is_none() {
                "warn"
            } else {
                "ok"
            },
            ..KpiTile::default()
        },
        KpiTile {
            label: "Audiences",
            value: input.audiences.to_string(),
            note: "roles, groups and projects on the Audience grid tab".to_owned(),
            tone: "accent",
            ..KpiTile::default()
        },
    ]
}

pub(super) fn options(
    values: Vec<(String, String)>,
    all: &str,
    selected: Option<&str>,
) -> Vec<SelectOption> {
    let mut out = vec![SelectOption {
        value: String::new(),
        label: all.to_owned(),
        selected: selected.is_none(),
    }];
    out.extend(values.into_iter().map(|(value, label)| SelectOption {
        selected: selected == Some(value.as_str()),
        value,
        label,
    }));
    out
}
