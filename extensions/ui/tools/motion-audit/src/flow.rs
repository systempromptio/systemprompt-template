//! A scripted flow: a seed, the view drawing it, a viewport, the acts that
//! drive it and the transitions the reversal audit interrupts.
//!
//! The acts are the tour's own steps (an intent applied to the state, a key
//! pressed) plus a scroll request, which a list flow needs and a key cannot ask
//! for.

use systemprompt_ui_components::theme::rune::Tx;
use systemprompt_ui_tour::{Press, Step, View};

use crate::motion::{self, MotionScore};
use crate::reverse::{self, Reversal};
use crate::timing::{self, Timing};

/// One act of a flow.
#[derive(Debug)]
pub enum Act<S> {
    Intent(fn(&mut S)),
    Press(Press),
    Scroll(fn(&mut Tx)),
}

impl<S> Act<S> {
    pub const fn from_step(step: &Step<S>) -> Self {
        match step {
            Step::Intent(apply) => Self::Intent(*apply),
            Step::Press(key) => Self::Press(*key),
        }
    }

    pub const fn label(&self) -> &'static str {
        match self {
            Self::Intent(_) => "intent",
            Self::Press(_) => "key",
            Self::Scroll(_) => "scroll",
        }
    }
}

/// A change of state the reversal audit plays forward and takes back part of
/// the way through.
#[derive(Debug)]
pub struct Reversible<S> {
    pub name: &'static str,
    pub forward: fn(&mut S),
    pub back: fn(&mut S),
}

#[derive(Debug)]
pub struct Flow<S: 'static> {
    pub id: &'static str,
    pub purpose: &'static str,
    pub seed: fn() -> S,
    pub view: View<S>,
    pub viewport: (f32, f32),
    pub acts: &'static [Act<S>],
    pub transitions: &'static [Reversible<S>],
}

/// A flow with its state type erased, so flows of different screens sit in
/// one list.
pub trait Audit {
    fn id(&self) -> &'static str;
    fn purpose(&self) -> &'static str;
    fn motion(&self) -> MotionScore;
    fn reversals(&self) -> Vec<Reversal>;
    fn timing(&self) -> Timing;
}

impl<S: 'static> Audit for Flow<S> {
    fn id(&self) -> &'static str {
        self.id
    }

    fn purpose(&self) -> &'static str {
        self.purpose
    }

    fn motion(&self) -> MotionScore {
        motion::score(self)
    }

    fn reversals(&self) -> Vec<Reversal> {
        reverse::score(self)
    }

    fn timing(&self) -> Timing {
        timing::measure(self)
    }
}
