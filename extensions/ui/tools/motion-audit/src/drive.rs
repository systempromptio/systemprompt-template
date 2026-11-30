//! Starting a flow's runtime, in full or reduced motion, and applying its
//! acts, on the virtual clock at 60 frames a second.

use systemprompt_ui_components::theme::rune::{Env, Runtime};

use crate::flow::{Act, Flow};

pub const HZ: f64 = 60.0;
pub const DT: f64 = 1.0 / HZ;

// Why: two seconds outlasts every allowed motion many times over, so a
// flow played for it after an act has come to rest unless something loops
// or never settles.
pub const PLAY_FRAMES: usize = 120;

// Why: a light scheme at scale 2, the tour's reference cell; the debug
// build's live-only self-check is turned off so it adds no commit.
pub fn start<S: 'static>(flow: &Flow<S>, reduced: bool) -> Runtime<S> {
    let mut rt = Runtime::new(
        (flow.seed)(),
        flow.view,
        flow.viewport,
        Env::new(false, 2.0),
    );
    rt.check_live_only(false);
    rt.set_tab_visits_controls(true);
    rt.set_system_reduced_motion(reduced);
    rt
}

pub fn step<S: 'static>(rt: &mut Runtime<S>) {
    rt.frame(DT);
}

pub fn apply<S: 'static>(rt: &mut Runtime<S>, act: &Act<S>) {
    match act {
        Act::Intent(f) => rt.update(|s, _| f(s)),
        Act::Press(key) => rt.key(key.event()),
        Act::Scroll(f) => rt.update(|_, tx| f(tx)),
    }
}
