//! The live tour's scenes held to the native bar: every scene in every
//! cell of the brand, one thread per cell, as the state tour's runner
//! runs its cells (a cell runs start to capture on one thread, which is
//! where the motion witness lives).

use std::thread;

use systemprompt_ui_desktop::live::prefs::FIRST_SIZE;
use systemprompt_ui_desktop::live::view;
use systemprompt_ui_tour::cell::{self, Cell};
use systemprompt_ui_tour::{capture, native};
use systemprompt_ui_views::components::theme::Embedded;

use super::{Observed, Scene, cells};

// Why: a capture walks the whole tree on the thread's stack, as the state
// tour's workers do.
const STACK: usize = 64 * 1024 * 1024;

fn one_cell(observed: &Observed, scenes: &[Scene], at: Cell) -> Vec<String> {
    let mut broken = Vec::new();
    for scene in scenes {
        let app = match (scene.build)(observed) {
            Ok(app) => app,
            Err(cause) => {
                broken.push(format!("{} ({}): {cause}", scene.name, at.describe()));
                continue;
            },
        };
        let viewport = cell::viewport(at.size, FIRST_SIZE);
        let mut rt = capture::start(app, view::view, at, viewport);
        let got = capture::capture(&mut rt, viewport, Vec::new());
        if let Err(cause) = native::check(&got) {
            broken.push(format!("{} ({}): {cause}", scene.name, at.describe()));
        }
    }
    broken
}

/// Each of `scenes` in every cell of `brand`; what breaks the native bar,
/// named by scene and cell. Empty when everything holds.
#[must_use]
pub fn hold_scenes(observed: &Observed, brand: Embedded, scenes: &[Scene]) -> Vec<String> {
    thread::scope(|scope| {
        let workers: Vec<_> = cells(brand)
            .into_iter()
            .map(|at| {
                thread::Builder::new()
                    .stack_size(STACK)
                    .spawn_scoped(scope, move || one_cell(observed, scenes, at))
            })
            .collect();
        workers
            .into_iter()
            .flat_map(|worker| match worker {
                Ok(handle) => handle
                    .join()
                    .unwrap_or_else(|_| vec!["a tour cell's thread panicked".to_owned()]),
                Err(e) => vec![format!("no thread for a tour cell: {e}")],
            })
            .collect()
    })
}

/// Every scene, the session's and the destinations', in every cell.
#[must_use]
pub fn hold(observed: &Observed, brand: Embedded) -> Vec<String> {
    let mut broken = hold_scenes(observed, brand, super::SCENES);
    broken.extend(hold_scenes(observed, brand, super::states::SCENES));
    broken
}
