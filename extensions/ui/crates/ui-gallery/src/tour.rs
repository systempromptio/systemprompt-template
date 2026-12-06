//! The gallery's tour: every story rendered in Rune's in-process runtime for
//! each scheme and brand, captured and checked against its expectation with
//! the shared tour crate.

use std::path::Path;

use systemprompt_ui_tour::capture::{self, Capture};
use systemprompt_ui_tour::cell::{BRAND_SCHEME, Cell, viewport};
use systemprompt_ui_tour::expect::{self, Expectation, Subject};
use systemprompt_ui_tour::{TourError, files};

use crate::story::{Gallery, SIZE, Story};
use crate::{all, app};

pub fn capture(index: usize, story: &Story, cell: Cell) -> Capture {
    let state = Gallery::new(Some(index), cell.brand, false);
    let size = viewport(story.size, SIZE);
    let mut rt = capture::start(state, app::stage_view, cell, size);
    for _ in 0..story.tabs {
        capture::tab(&mut rt);
    }
    capture::capture(&mut rt, size, Vec::new())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Check,
    Update,
}

const fn subject(story: &Story) -> Subject<'static> {
    Subject {
        id: story.id,
        element: story.subject,
        purpose: story.purpose,
    }
}

fn expectation(
    mode: Mode,
    dir: &Path,
    story: &Story,
    first: &Capture,
) -> Result<Expectation, TourError> {
    let path = expect::path(dir, story.id);
    if mode == Mode::Update {
        let mut output = Expectation::from_capture(&subject(story), first)?;
        // Why: layout rules are written by hand, so an update keeps them.
        if let Ok(old) = Expectation::load(&path) {
            output.layout = old.layout;
        }
        output.save(&path)?;
        return Ok(output);
    }
    Expectation::load(&path)
}

pub fn run(mode: Mode, out: &Path, dir: &Path) -> Vec<String> {
    let mut failures = Vec::new();
    for (index, story) in all().iter().enumerate() {
        let captures: Vec<(Cell, Capture)> = BRAND_SCHEME
            .iter()
            .map(|&cell| (cell, capture(index, story, cell)))
            .collect();
        let wanted = expectation(mode, dir, story, &captures[0].1);
        for (cell, got) in &captures {
            let fail = |msg: String| {
                format!(
                    "{} scheme {} brand {}: {msg}",
                    story.id,
                    cell.scheme(),
                    cell.brand.id()
                )
            };
            if let Err(e) = files::write_tree(&out.join(story.id), *cell, &got.tree) {
                failures.push(fail(e.to_string()));
            }
            match &wanted {
                Ok(want) => {
                    if let Err(e) = want.check(got) {
                        failures.push(fail(e.to_string()));
                    }
                },
                Err(e) => failures.push(fail(e.to_string())),
            }
        }
    }
    let known: Vec<_> = all().iter().map(|s| expect::path(dir, s.id)).collect();
    failures.extend(files::stale(dir, &known));
    failures
}
