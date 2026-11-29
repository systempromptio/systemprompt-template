//! Runs the desktop tour: every state over its cells, the trees written
//! under the output directory, each cell checked against the state's
//! expectation, and stale expectations reported.

use std::path::Path;

use systemprompt_ui_tour::cell::Cell;
use systemprompt_ui_tour::expect::{self, Expectation, Subject};
use systemprompt_ui_tour::{Capture, TourError, files};

use super::{STATES, TourState};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Check,
    Update,
}

fn expectation(
    mode: Mode,
    dir: &Path,
    state: &TourState,
    first: &Capture,
) -> Result<Expectation, TourError> {
    let path = expect::path(dir, &state.expect_id());
    if mode == Mode::Update {
        let subject = Subject {
            id: state.id,
            subject: state.subject,
            purpose: state.purpose,
        };
        let mut made = Expectation::from_capture(&subject, first)?;
        // Why: layout and focus rules are written by hand, so an update
        // keeps them.
        if let Ok(old) = Expectation::load(&path) {
            made.layout = old.layout;
        }
        made.save(&path)?;
        return Ok(made);
    }
    Expectation::load(&path)
}

pub fn run(mode: Mode, out: &Path, dir: &Path) -> (Vec<String>, usize) {
    let (mut failures, mut cells) = (Vec::new(), 0);
    for state in STATES {
        let captures: Vec<(Cell, Capture)> = state
            .cells()
            .into_iter()
            .map(|cell| (cell, state.capture(cell)))
            .collect();
        cells += captures.len();
        let Some((_, first)) = captures.first() else {
            failures.push(format!("{}: the state runs in no scheme", state.id));
            continue;
        };
        let wanted = expectation(mode, dir, state, first);
        for (cell, got) in &captures {
            let fail = |msg: String| format!("{} {}: {msg}", state.id, cell.describe());
            if let Err(e) = files::write_tree(&out.join(state.id), *cell, &got.tree) {
                failures.push(fail(e.to_string()));
            }
            match &wanted {
                Ok(want) => {
                    if let Err(e) = want.check(got) {
                        failures.push(fail(e));
                    }
                },
                Err(e) => failures.push(fail(e.to_string())),
            }
        }
    }
    let known: Vec<_> = STATES
        .iter()
        .map(|s| expect::path(dir, &s.expect_id()))
        .collect();
    failures.extend(files::stale(dir, &known));
    (failures, cells)
}
