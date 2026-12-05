//! The desktop state tour: every registered screen state driven from its seed
//! and script in Rune's in-process runtime over the matrix (scheme,
//!
//! brand, motion, size class) and checked against
//! `tour/<group>/<id>.expect.json` (gate G7 for screens).

mod conversation;
mod dock;
#[cfg(test)]
mod dock_tests;
mod frame;
#[cfg(test)]
mod frame_tests;
mod inline;
#[cfg(test)]
mod inline_tests;
mod known;
mod pages;
mod registry;
mod registry_dock;
mod registry_flow;
mod registry_frame;
mod registry_inline;
mod registry_pages;
mod registry_pages_extra;
mod registry_pages_more;
mod registry_talk;
mod registry_work;
pub mod run;
#[cfg(test)]
mod talk_tests;

use systemprompt_ui_desktop::live::LiveApp;
use systemprompt_ui_tour::cell::{self, Cell, SizeClass};
use systemprompt_ui_tour::{Capture, Script};
use systemprompt_ui_views::hello::{self, SIZE, State};

use crate::frame_app::{self, FrameApp, TourCell};

// Why: one list in registry order (the hello view and the frame's states,
// the three columns and the working pane, then the conversation's, the
// composer's place, then the flows), so every run reports alike.
pub fn states() -> impl Iterator<Item = &'static TourState> {
    registry::STATES
        .iter()
        .chain(registry_frame::STATES)
        .chain(registry_work::STATES)
        .chain(registry_talk::STATES)
        .chain(registry_inline::STATES)
        .chain(registry_dock::STATES)
        .chain(registry_flow::STATES)
}

// Why: the page states, each page the window draws from fixture data, for
// the styling review; the tree gate walks them with `states` (`all`).
pub fn pages() -> impl Iterator<Item = &'static TourState> {
    registry_pages::STATES
        .iter()
        .chain(registry_pages_more::STATES)
        .chain(registry_pages_extra::STATES)
}

pub fn all() -> impl Iterator<Item = &'static TourState> {
    states().chain(pages())
}

const HELLO: Script<State> = Script {
    seed: State::default,
    view: hello::view,
    regular: SIZE,
    steps: &[],
};

/// A scheme a state runs in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scheme {
    Light,
    Dark,
}

/// Which screen a state draws, with the script that reaches it. One variant
/// per screen state type, so each keeps its own typed seed.
#[derive(Debug, Clone, Copy)]
pub enum Screen {
    Hello(&'static Script<State>),
    Frame(&'static Script<FrameApp>),
    Live(&'static Script<LiveApp>),
}

/// One state of the tour.
///
/// `id` is the old tour's slug where the state ports a row of `states.txt`, and
/// `row` that row's number; `group` is the directory under `tour/` holding its
/// expectation; `screen` names the screen in `tour/SCREENS.tsv`; `subject` is
/// the key of the element the state is about and `purpose` what it shows.
#[derive(Debug, Clone, Copy)]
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
    // Why: the live window never draws Compact (the desktop's minimum
    // window width is above the compact break), so a page captured there
    // is the phone's frame, not the desktop's page.
    pub fn cells(&self) -> Vec<Cell> {
        let dark: Vec<bool> = self.schemes.iter().map(|s| *s == Scheme::Dark).collect();
        let cells = cell::matrix(&dark);
        match self.script {
            Screen::Live(_) => cells
                .into_iter()
                .filter(|c| c.size != SizeClass::Compact)
                .collect(),
            _ => cells,
        }
    }

    pub fn capture(&self, cell: Cell) -> Capture {
        match self.script {
            Screen::Hello(script) => script.capture(cell),
            Screen::Frame(script) => {
                let at = TourCell {
                    brand: cell.brand,
                    width: cell::viewport(cell.size, script.regular).0,
                };
                frame_app::with_cell(at, || script.capture(cell))
            },
            Screen::Live(script) => script.capture(cell),
        }
    }

    pub const fn regular(&self) -> (f32, f32) {
        match self.script {
            Screen::Hello(script) => script.regular,
            Screen::Frame(script) => script.regular,
            Screen::Live(script) => script.regular,
        }
    }

    // Why: the frame has one layout per size class (a drawer and a pushed
    // pane at Compact, three columns wider), so its compact and wide cells
    // keep their own expectations beside the regular one.
    pub fn expect_id(&self, cell: Cell) -> String {
        let suffix = match (&self.script, cell.size) {
            (Screen::Frame(_), SizeClass::Compact) => ".compact",
            (Screen::Frame(_), SizeClass::Wide) => ".wide",
            _ => "",
        };
        format!("{}/{}{suffix}", self.group, self.id)
    }
}

pub fn find(id: &str) -> Option<&'static TourState> {
    all().find(|s| s.id == id)
}
