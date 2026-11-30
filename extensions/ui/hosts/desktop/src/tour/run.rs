//! Runs the desktop tour: every state over its cells, the trees written
//! under the output directory, each cell checked against the expectation its
//! cell keeps, and stale expectations reported.

use std::path::{Path, PathBuf};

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
    path: &Path,
    state: &TourState,
    first: &Capture,
) -> Result<Expectation, TourError> {
    if mode == Mode::Update {
        let subject = Subject {
            id: state.id,
            subject: state.subject,
            purpose: state.purpose,
        };
        let mut made = Expectation::from_capture(&subject, first)?;
        // Why: layout and focus rules are written by hand, so an update
        // keeps them.
        if let Ok(old) = Expectation::load(path) {
            made.layout = old.layout;
        }
        made.save(path)?;
        return Ok(made);
    }
    Expectation::load(path)
}

// Why: the first cell of each expectation is its reference (the matrix puts
// the systemprompt light cell of each size class first), so an update writes
// each from its own reference and checks the rest against it.
fn check_state(
    mode: Mode,
    out: &Path,
    dir: &Path,
    state: &TourState,
    known: &mut Vec<PathBuf>,
) -> (Vec<String>, usize) {
    let mut failures = Vec::new();
    let cells = state.cells();
    if cells.is_empty() {
        return (
            vec![format!("{}: the state runs in no scheme", state.id)],
            0,
        );
    }
    let mut wanted: Vec<(PathBuf, Result<Expectation, TourError>)> = Vec::new();
    for cell in &cells {
        let got = state.capture(*cell);
        let path = expect::path(dir, &state.expect_id(*cell));
        if !wanted.iter().any(|(p, _)| *p == path) {
            let made = expectation(mode, &path, state, &got);
            known.push(path.clone());
            wanted.push((path.clone(), made));
        }
        let fail = |msg: String| format!("{} {}: {msg}", state.id, cell.describe());
        if let Err(e) = files::write_tree(&out.join(state.id), *cell, &got.tree) {
            failures.push(fail(e.to_string()));
        }
        match wanted.iter().find(|(p, _)| *p == path).map(|(_, w)| w) {
            Some(Ok(want)) => {
                if let Err(e) = want.check(&got) {
                    failures.push(fail(e));
                }
            },
            Some(Err(e)) => failures.push(fail(e.to_string())),
            None => {},
        }
    }
    (failures, cells.len())
}

pub fn run(mode: Mode, out: &Path, dir: &Path) -> (Vec<String>, usize) {
    let (mut failures, mut cells) = (Vec::new(), 0);
    let mut known = Vec::new();
    for state in STATES {
        let (failed, n) = check_state(mode, out, dir, state, &mut known);
        failures.extend(failed);
        cells += n;
    }
    failures.extend(files::stale(dir, &known));
    (failures, cells)
}
