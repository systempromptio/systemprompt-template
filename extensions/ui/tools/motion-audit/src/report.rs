//! The audit's report: one entry per flow with its N1 (the only motion
//! allowed), U2 and U4 results,
//! written as JSON and as a table a person reads in a workflow log.

use serde::Serialize;

use crate::flow::Audit;
use crate::motion::MotionScore;
use crate::reverse::Reversal;
use crate::timing::Timing;

#[derive(Debug, Clone, Serialize)]
pub struct FlowReport {
    pub id: &'static str,
    pub purpose: &'static str,
    pub motion_pass: bool,
    pub u2_pass: bool,
    pub motion: MotionScore,
    pub reversals: Vec<Reversal>,
    pub timing: Timing,
}

#[derive(Debug, Clone, Serialize)]
pub struct Report {
    pub profile: &'static str,
    pub flows: Vec<FlowReport>,
    pub over_budget: Vec<String>,
    pub budgets_provisional: bool,
}

pub fn run(flow: &dyn Audit) -> FlowReport {
    let motion = flow.motion();
    let reversals = flow.reversals();
    FlowReport {
        id: flow.id(),
        purpose: flow.purpose(),
        motion_pass: motion.pass(),
        u2_pass: reversals.iter().all(Reversal::pass),
        motion,
        reversals,
        timing: flow.timing(),
    }
}

const fn word(pass: bool) -> &'static str {
    if pass { "pass" } else { "FAIL" }
}

impl Report {
    pub fn failed(&self) -> bool {
        let motion = self.flows.iter().any(|f| !f.motion_pass || !f.u2_pass);
        motion || (!self.budgets_provisional && !self.over_budget.is_empty())
    }

    pub fn table(&self) -> String {
        let mut out = String::new();
        out.push_str(&format!(
            "{:<20} {:<4} {:<4} {:>7} {:>8} {:>8} {:>7} {:>8}\n",
            "flow", "N1", "U2", "commits", "p95 ms", "max ms", "mounts", "cold ms"
        ));
        for f in &self.flows {
            let t = &f.timing;
            out.push_str(&format!(
                "{:<20} {:<4} {:<4} {:>7} {:>8.2} {:>8.2} {:>7} {:>8.1}\n",
                f.id,
                word(f.motion_pass),
                word(f.u2_pass),
                t.commits,
                t.commit_p95_ms,
                t.commit_max_ms,
                t.mounts_max,
                t.cold_start_ms
            ));
            for i in &f.motion.issues {
                out.push_str(&format!(
                    "  N1 {} {} @{}: {}\n",
                    i.kind, i.element, i.frame, i.detail
                ));
            }
            for r in f.reversals.iter().filter(|r| !r.pass()) {
                for p in &r.problems {
                    out.push_str(&format!("  U2 {} at {}: {p}\n", r.transition, r.fraction));
                }
            }
        }
        let status = if self.budgets_provisional {
            "provisional, reported"
        } else {
            "frozen"
        };
        for o in &self.over_budget {
            out.push_str(&format!("  U4 ({status}) {o}\n"));
        }
        out.push_str(&format!("build profile: {}\n", self.profile));
        out
    }
}
