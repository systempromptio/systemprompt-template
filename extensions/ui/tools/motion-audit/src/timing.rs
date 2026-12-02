//! U4, instant response: wall-clock time of every frame that ran a view commit,
//! the most elements mounted at once, and the cold start from building the
//! runtime to its first frame with content.
//!
//! Frames run on the virtual clock; only their cost is read from the wall. A
//! committing frame is timed whole (commit, layout, paint), so the figure
//! bounds the commit from above.

use std::time::Instant;

use serde::Serialize;
use systemprompt_ui_components::theme::rune::Runtime;

use crate::drive::{self, DT, PLAY_FRAMES};
use crate::flow::{Act, Flow};

#[derive(Debug, Clone, Serialize, Copy)]
pub struct Timing {
    pub cold_start_ms: f64,
    pub commits: usize,
    pub commit_p95_ms: f64,
    pub commit_max_ms: f64,
    pub mounts_max: usize,
}

fn ms(since: Instant) -> f64 {
    since.elapsed().as_secs_f64() * 1000.0
}

// Why: nearest rank, so the p95 of a few commits is one that happened.
pub fn p95(sorted: &[f64]) -> f64 {
    if sorted.is_empty() {
        return 0.0;
    }
    let rank = ((sorted.len() as f64) * 0.95).ceil() as usize;
    sorted[rank.clamp(1, sorted.len()) - 1]
}

pub fn measure<S: 'static>(flow: &Flow<S>) -> Timing {
    let cold = Instant::now();
    let mut rt = drive::start(flow, false);
    rt.frame(0.0);
    let cold_start_ms = ms(cold);
    let mut times = Vec::new();
    let mut mounts = 0;
    // Why: an act's update commits before the frame it lands on, so the act
    // and that frame are timed as one.
    let mut frame = |rt: &mut Runtime<S>, act: Option<&Act<S>>| {
        let before = rt.stats.commits;
        let at = Instant::now();
        if let Some(act) = act {
            drive::apply(rt, act);
        }
        rt.frame(DT);
        let took = ms(at);
        if rt.stats.commits > before {
            times.push(took);
        }
        mounts = mounts.max(rt.elements().iter().filter(|e| !e.exiting).count());
    };
    for _ in 0..PLAY_FRAMES {
        frame(&mut rt, None);
    }
    for act in flow.acts {
        frame(&mut rt, Some(act));
        for _ in 1..PLAY_FRAMES {
            frame(&mut rt, None);
        }
    }
    times.sort_by(f64::total_cmp);
    Timing {
        cold_start_ms,
        commits: times.len(),
        commit_p95_ms: p95(&times),
        commit_max_ms: times.last().copied().unwrap_or(0.0),
        mounts_max: mounts,
    }
}

#[cfg(test)]
mod tests {
    use super::p95;

    #[test]
    fn p95_is_a_sample_by_nearest_rank() {
        assert!(p95(&[]).abs() < f64::EPSILON);
        assert!((p95(&[1.0]) - 1.0).abs() < f64::EPSILON);
        let twenty: Vec<f64> = (1..=20).map(f64::from).collect();
        assert!((p95(&twenty) - 19.0).abs() < f64::EPSILON);
    }
}
