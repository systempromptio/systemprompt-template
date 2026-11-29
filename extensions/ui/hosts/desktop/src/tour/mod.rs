//! The desktop state tour: every registered screen state driven from its
//! seed and script in Rune's in-process runtime over the matrix (scheme,
//! brand, motion, size class) and checked against
//! `tour/<group>/<id>.expect.json` (gate G7 for screens).

mod registry;
pub mod run;

use systemprompt_ui_tour::cell::{self, Cell};
use systemprompt_ui_tour::{Capture, Script};
use systemprompt_ui_views::hello;

pub use registry::STATES;

/// A scheme a state runs in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scheme {
    Light,
    Dark,
}

/// Which screen a state draws, with the script that reaches it. One variant
/// per screen state type, so each keeps its own typed seed.
pub enum Screen {
    Hello(&'static Script<hello::State>),
}

/// One state of the tour. `id` is the old tour's slug where the state
/// ports a row of `states.txt`, and `row` that row's number; `group` is
/// the directory under `tour/` holding its expectation; `screen` names the
/// screen in `tour/SCREENS.tsv`; `subject` is the key of the element the
/// state is about and `purpose` what it shows.
pub struct TourState {
    pub id: &'static str,
    pub row: Option<&'static str>,
    pub group: &'static str,
    pub screen: &'static str,
    pub title: &'static str,
    pub subject: &'static str,
    pub purpose: &'static str,
    pub schemes: &'static [Scheme],
    pub script: Screen,
}

impl TourState {
    pub fn cells(&self) -> Vec<Cell> {
        let dark: Vec<bool> = self.schemes.iter().map(|s| *s == Scheme::Dark).collect();
        cell::matrix(&dark)
    }

    pub fn capture(&self, cell: Cell) -> Capture {
        match self.script {
            Screen::Hello(script) => script.capture(cell),
        }
    }

    pub const fn regular(&self) -> (f32, f32) {
        match self.script {
            Screen::Hello(script) => script.regular,
        }
    }

    pub fn expect_id(&self) -> String {
        format!("{}/{}", self.group, self.id)
    }
}

pub fn find(id: &str) -> Option<&'static TourState> {
    STATES.iter().find(|s| s.id == id)
}
