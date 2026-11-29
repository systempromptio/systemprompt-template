//! The in-process tour: every story rendered in Rune's test runtime for each
//! scheme and brand, its accessibility tree captured with the busy flags and
//! the Tab order, and checked against its expectation. No GPU is needed.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

// JSON: the accessibility tree is the toolkit's own JSON dump.
use serde_json::Value;
use systemprompt_ui_components::theme::Embedded;
use systemprompt_ui_components::theme::rune::{ElementInfo, Env, Key, KeyEvent, Mods, Runtime};

use crate::error::GalleryError;
use crate::expect::{self, Expectation};
use crate::layout::Geometry;
use crate::story::{Gallery, SIZE, Story};
use crate::{all, app};

const STEP: f64 = 1.0 / 60.0;
const SETTLE_FRAMES: usize = 90;
const MAX_STOPS: usize = 16;

/// One cell of the matrix: a brand in a scheme.
#[derive(Debug, Clone, Copy)]
pub struct Cell {
    pub brand: Embedded,
    pub dark: bool,
}

impl Cell {
    pub const fn scheme(self) -> &'static str {
        if self.dark { "dark" } else { "light" }
    }

    pub fn name(self) -> String {
        format!("{}-{}", self.brand.id(), self.scheme())
    }
}

// Why: the reference brand in light first, so an update writes from it and
// the other three cells are checked against what it wrote.
pub const CELLS: [Cell; 4] = [
    Cell {
        brand: Embedded::Systemprompt,
        dark: false,
    },
    Cell {
        brand: Embedded::Systemprompt,
        dark: true,
    },
    Cell {
        brand: Embedded::Graphite,
        dark: false,
    },
    Cell {
        brand: Embedded::Graphite,
        dark: true,
    },
];

/// What one story looks like to a reader in one cell, and where each keyed
/// element is drawn.
pub struct Capture {
    pub tree: Value,
    pub busy: BTreeSet<String>,
    pub elements: BTreeMap<String, Value>,
    pub geometry: Vec<Geometry>,
    pub focus: Vec<String>,
}

fn settle(rt: &mut Runtime<Gallery>) {
    for _ in 0..SETTLE_FRAMES {
        rt.frame(STEP);
    }
}

fn tab(rt: &mut Runtime<Gallery>) {
    rt.key(KeyEvent {
        key: Key::Tab,
        mods: Mods::default(),
    });
    settle(rt);
}

// Why: focus often lands on an inner part with no key (a field's editor), so
// a stop is named by the nearest keyed element that holds it.
fn focused(rt: &Runtime<Gallery>) -> Option<String> {
    let elements = rt.elements();
    let at = elements.iter().find(|e| e.focused && !e.exiting)?;
    let within = |p: &str| at.path == p || at.path.starts_with(&format!("{p}/"));
    elements
        .iter()
        .filter(|e| e.key.is_some() && !e.exiting && within(&e.path))
        .max_by_key(|e| e.path.len())
        .and_then(|e| e.key.clone())
        .or_else(|| Some(at.path.clone()))
}

// Why: an element is named by its keyed ancestors as a tree node is, so a
// layout rule can pick out a key Rune repeats.
fn geometry(all: &[ElementInfo]) -> Vec<Geometry> {
    let chain = |mut at: Option<usize>| {
        let mut keys = Vec::new();
        while let Some(i) = at {
            if let Some(k) = &all[i].key {
                keys.push(k.clone());
            }
            at = all[i].parent;
        }
        keys.reverse();
        keys
    };
    all.iter()
        .enumerate()
        .filter(|(_, e)| !e.exiting && e.key.is_some())
        .map(|(i, e)| Geometry {
            chain: chain(Some(i)),
            rect: e.rect,
            text_size: e.text_style.as_ref().map(|s| s.size),
        })
        .collect()
}

pub fn capture(index: usize, story: &Story, cell: Cell) -> Capture {
    let state = Gallery::new(Some(index), cell.brand, false);
    let mut rt = Runtime::new(state, app::stage_view, SIZE, Env::new(cell.dark, 2.0));
    rt.set_tab_visits_controls(true);
    rt.frame(0.0);
    settle(&mut rt);
    for _ in 0..story.tabs {
        tab(&mut rt);
    }
    let tree = rt.accessibility_json();
    let busy = rt
        .accessibility_tree()
        .nodes
        .iter()
        .filter(|(_, n)| n.is_busy())
        .filter_map(|(_, n)| n.author_id().map(str::to_owned))
        .collect();
    let all = rt.elements();
    let geometry = geometry(&all);
    let elements = all
        .into_iter()
        .filter(|e| !e.exiting)
        .filter_map(|e| {
            let key = e.key?;
            let mut node = serde_json::Map::new();
            node.insert("key".to_owned(), Value::from(key.clone()));
            node.insert("role".to_owned(), Value::from(e.role));
            if let Some(label) = e.label {
                node.insert("name".to_owned(), Value::from(label));
            }
            Some((key, Value::Object(node)))
        })
        .collect();
    let mut focus: Vec<String> = Vec::new();
    for _ in 0..MAX_STOPS {
        tab(&mut rt);
        match focused(&rt) {
            Some(key) if !focus.contains(&key) => focus.push(key),
            _ => break,
        }
    }
    Capture {
        tree,
        busy,
        elements,
        geometry,
        focus,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Check,
    Update,
}

fn write_tree(out: &Path, story: &Story, cell: Cell, tree: &Value) -> Result<(), GalleryError> {
    let dir = out.join(story.id);
    fs::create_dir_all(&dir).map_err(GalleryError::io(&dir))?;
    let path = dir.join(format!("{}.a11y.json", cell.name()));
    let text = serde_json::to_string_pretty(tree).map_err(GalleryError::json(&path))?;
    fs::write(&path, text + "\n").map_err(GalleryError::io(&path))
}

fn expectation(
    mode: Mode,
    dir: &Path,
    story: &Story,
    first: &Capture,
) -> Result<Expectation, GalleryError> {
    let path = expect::path(dir, story.id);
    if mode == Mode::Update {
        let mut made = Expectation::from_capture(story, first)?;
        // Why: layout rules are written by hand, so an update keeps them.
        if let Ok(old) = Expectation::load(&path) {
            made.layout = old.layout;
        }
        made.save(&path)?;
        return Ok(made);
    }
    Expectation::load(&path)
}

pub fn run(mode: Mode, out: &Path, dir: &Path) -> Vec<String> {
    let mut failures = Vec::new();
    for (index, story) in all().iter().enumerate() {
        let captures: Vec<(Cell, Capture)> = CELLS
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
            if let Err(e) = write_tree(out, story, *cell, &got.tree) {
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
    failures.extend(stale(dir));
    failures
}

fn files(dir: &Path, found: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            files(&path, found);
        } else if path.to_string_lossy().ends_with(expect::SUFFIX) {
            found.push(path);
        }
    }
}

// Why: an expectation without a story would pass forever
// unread, so it fails the tour until it is deleted.
fn stale(dir: &Path) -> Vec<String> {
    let mut found = Vec::new();
    files(dir, &mut found);
    found
        .into_iter()
        .filter(|p| !all().iter().any(|s| expect::path(dir, s.id) == *p))
        .map(|p| format!("{}: no story has this expectation; delete it", p.display()))
        .collect()
}
