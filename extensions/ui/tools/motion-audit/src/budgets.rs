//! `extensions/ui/budgets.json`: per flow the commit p95, the commit max and
//! the mount bound, and the cold start.
//!
//! A measurement over a frozen budget fails; over a provisional one it is
//! reported and passes, since the provisional numbers are the plan's and the
//! hosted run's measurements freeze them. scripts/check-ui-budgets.sh keeps the
//! file from loosening.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::error::AuditError;
use crate::timing::Timing;

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FlowBudget {
    pub commit_p95_ms: f64,
    pub commit_max_ms: f64,
    pub mounts_max: usize,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Budgets {
    pub provisional: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    pub cold_start_ms: f64,
    pub flows: BTreeMap<String, FlowBudget>,
}

impl Budgets {
    pub fn load(path: &Path) -> Result<Self, AuditError> {
        let text = fs::read_to_string(path).map_err(AuditError::io(path))?;
        serde_json::from_str(&text).map_err(AuditError::json(path))
    }

    // Why: a flow measured with no budget is reported too, so a new flow
    // cannot run unbudgeted.
    pub fn over(&self, measured: &[(&str, &Timing)]) -> Vec<String> {
        let mut out = Vec::new();
        for (id, t) in measured {
            let Some(b) = self.flows.get(*id) else {
                out.push(format!("{id}: no budget in budgets.json"));
                continue;
            };
            if t.commit_p95_ms > b.commit_p95_ms {
                out.push(format!(
                    "{id}: commit p95 {:.2} ms over {} ms",
                    t.commit_p95_ms, b.commit_p95_ms
                ));
            }
            if t.commit_max_ms > b.commit_max_ms {
                out.push(format!(
                    "{id}: commit max {:.2} ms over {} ms",
                    t.commit_max_ms, b.commit_max_ms
                ));
            }
            if t.mounts_max > b.mounts_max {
                out.push(format!(
                    "{id}: {} mounted over {}",
                    t.mounts_max, b.mounts_max
                ));
            }
            if t.cold_start_ms > self.cold_start_ms {
                out.push(format!(
                    "{id}: cold start {:.1} ms over {} ms",
                    t.cold_start_ms, self.cold_start_ms
                ));
            }
        }
        out
    }
}

// Why: a measured number rounded up to the next quarter millisecond, so the
// frozen budget sits just above what the hosted runner did.
const fn up(ms: f64) -> f64 {
    (ms * 4.0).ceil() / 4.0
}

// Why: the measurements in budgets.json's own shape, frozen, so the
// integrator pastes them over the provisional file.
pub fn measured(measured: &[(&str, &Timing)]) -> Budgets {
    let cold = measured
        .iter()
        .map(|(_, t)| t.cold_start_ms)
        .fold(0.0, f64::max);
    Budgets {
        provisional: false,
        note: None,
        cold_start_ms: up(cold),
        flows: measured
            .iter()
            .map(|(id, t)| {
                let b = FlowBudget {
                    commit_p95_ms: up(t.commit_p95_ms),
                    commit_max_ms: up(t.commit_max_ms),
                    mounts_max: t.mounts_max,
                };
                ((*id).to_owned(), b)
            })
            .collect(),
    }
}
