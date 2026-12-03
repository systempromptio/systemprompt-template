//! Runs the desktop tour: every state (or those of the named groups) over its
//! cells, on as many threads as asked, each thread with its own Rune runtime
//! per cell.
//!
//! The trees are written under the output directory, each cell is checked
//! against the expectation its cell keeps, listed known failures are checked on
//! their own, and stale expectations and stale known failures are reported.
//! Results are gathered in registry order, so the output is the same whatever
//! the thread count.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

use systemprompt_ui_tour::expect::{self, Expectation, Subject};
use systemprompt_ui_tour::{Capture, TourError, files};

use super::known::{self, ListedFailure, rule_id};
use super::{TourState, states};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Check,
    Update,
}

/// What to run: the mode, where trees go, where expectations live, the
/// groups to run (all when empty) and the worker threads.
#[derive(Debug)]
pub struct Plan<'a> {
    pub mode: Mode,
    pub out: &'a Path,
    pub dir: &'a Path,
    pub groups: &'a [String],
    pub jobs: usize,
}

// Why: a cell runs the whole Rune layout and a Tab walk; the default
// stack of a spawned thread is smaller than the main thread's.
pub(crate) const STACK: usize = 64 * 1024 * 1024;

#[derive(Default)]
struct Outcome {
    failures: Vec<String>,
    cells: usize,
    paths: Vec<PathBuf>,
    expects: Vec<String>,
    known_failed: BTreeSet<ListedFailure>,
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
            element: state.subject,
            purpose: state.purpose,
        };
        let mut output = Expectation::from_capture(&subject, first)?;
        // Why: layout and focus rules are written by hand, so an update
        // keeps them.
        if let Ok(old) = Expectation::load(path) {
            output.layout = old.layout;
        }
        output.save(path)?;
        return Ok(output);
    }
    Expectation::load(path)
}

// Why: the tree and focus order are checked first, then every layout rule
// on its own, named, so one failing rule masks none after it; a listed
// rule is recorded rather than failing the cell.
fn check_cell(
    want: &Expectation,
    expect_id: &str,
    got: &Capture,
    listed: &BTreeMap<ListedFailure, String>,
    out: &mut Outcome,
) -> Vec<String> {
    let mut tree = want.clone();
    tree.layout.clear();
    let order = ListedFailure {
        expect: expect_id.to_owned(),
        rule: known::FOCUS_ORDER.to_owned(),
    };
    // Why: the Tab order is one assertion too; when it is listed it is
    // compared on its own and the nodes are still checked.
    if listed.contains_key(&order) {
        if tree.focus != got.focus {
            out.known_failed.insert(order);
        }
        tree.focus.clone_from(&got.focus);
    }
    if let Err(e) = tree.check(got) {
        out.known_failed
            .extend(unevaluated(&want.layout, expect_id, listed));
        return vec![e.to_string()];
    }
    let mut failed = Vec::new();
    for rule in &want.layout {
        let key = ListedFailure {
            expect: expect_id.to_owned(),
            rule: rule_id(rule),
        };
        match rule.check(got) {
            Err(_) if listed.contains_key(&key) => {
                out.known_failed.insert(key);
            },
            Err(e) => failed.push(format!("[{}] {e}", key.rule)),
            Ok(()) => {},
        }
    }
    failed
}

// Why: a cell stopped by its tree, focus order or a native rule never
// evaluates its layout rules, so a listed one there has not been seen to
// hold and counts as still failing.
fn unevaluated(
    rules: &[systemprompt_ui_tour::Rule],
    expect_id: &str,
    listed: &BTreeMap<ListedFailure, String>,
) -> Vec<ListedFailure> {
    rules
        .iter()
        .map(|rule| ListedFailure {
            expect: expect_id.to_owned(),
            rule: rule_id(rule),
        })
        .filter(|key| listed.contains_key(key))
        .collect()
}

// Why: the first cell of each expectation is its reference (the matrix puts
// the systemprompt light cell of each size class first), so an update writes
// each from its own reference and checks the rest against it.
fn check_state(
    plan: &Plan<'_>,
    state: &TourState,
    listed: &BTreeMap<ListedFailure, String>,
) -> Outcome {
    let mut out = Outcome::default();
    let cells = state.cells();
    if cells.is_empty() {
        out.failures
            .push(format!("{}: the state runs in no scheme", state.id));
        return out;
    }
    let mut wanted: Vec<(PathBuf, Result<Expectation, TourError>)> = Vec::new();
    for cell in &cells {
        let got = state.capture(*cell);
        let expect_id = state.expect_id(*cell);
        let path = expect::path(plan.dir, &expect_id);
        if !wanted.iter().any(|(p, _)| *p == path) {
            let made = expectation(plan.mode, &path, state, &got);
            out.paths.push(path.clone());
            out.expects.push(expect_id.clone());
            wanted.push((path.clone(), made));
        }
        let fail = |msg: String| format!("{} {}: {msg}", state.id, cell.describe());
        if let Err(e) = files::write_tree(&plan.out.join(state.id), *cell, &got.tree) {
            out.failures.push(fail(e.to_string()));
        }
        let failed = match wanted.iter().find(|(p, _)| *p == path).map(|(_, w)| w) {
            Some(Ok(want)) => check_cell(want, &expect_id, &got, listed, &mut out),
            Some(Err(e)) => vec![e.to_string()],
            None => Vec::new(),
        };
        out.failures.extend(failed.into_iter().map(fail));
    }
    out.cells = cells.len();
    out
}

fn chosen(groups: &[String]) -> Vec<&'static TourState> {
    states()
        .filter(|s| groups.is_empty() || groups.iter().any(|g| g == s.group))
        .collect()
}

#[expect(
    clippy::panic,
    reason = "the tour cannot run when the system refuses its worker threads"
)]
fn parallel(
    plan: &Plan<'_>,
    run: &[&'static TourState],
    listed: &BTreeMap<ListedFailure, String>,
) -> Vec<Outcome> {
    let next = AtomicUsize::new(0);
    let done: Mutex<Vec<Option<Outcome>>> = Mutex::new((0..run.len()).map(|_| None).collect());
    thread::scope(|scope| {
        for _ in 0..plan.jobs.clamp(1, run.len().max(1)) {
            let worker = || loop {
                let i = next.fetch_add(1, Ordering::Relaxed);
                let Some(state) = run.get(i) else { break };
                let outcome = check_state(plan, state, listed);
                if let Ok(mut slots) = done.lock() {
                    slots[i] = Some(outcome);
                }
            };
            thread::Builder::new()
                .stack_size(STACK)
                .spawn_scoped(scope, worker)
                .unwrap_or_else(|e| panic!("ui-tour: no worker thread: {e}"));
        }
    });
    done.into_inner()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .into_iter()
        .map(Option::unwrap_or_default)
        .collect()
}

pub fn run(plan: &Plan<'_>) -> (Vec<String>, usize) {
    let run = chosen(plan.groups);
    if run.is_empty() {
        return (
            vec![format!("no state is in the groups {:?}", plan.groups)],
            0,
        );
    }
    let listed = known::load(plan.dir);
    let (mut failures, mut cells) = (Vec::new(), 0);
    let (mut paths, mut expects, mut failed) = (Vec::new(), BTreeSet::new(), BTreeSet::new());
    for outcome in parallel(plan, &run, &listed) {
        failures.extend(outcome.failures);
        cells += outcome.cells;
        paths.extend(outcome.paths);
        expects.extend(outcome.expects);
        failed.extend(outcome.known_failed);
    }
    for (entry, line) in &listed {
        if expects.contains(&entry.expect) && !failed.contains(entry) {
            failures.push(format!(
                "{}: {} {} now holds in every cell; delete its line: {line}",
                known::FILE,
                entry.expect,
                entry.rule
            ));
        } else if plan.groups.is_empty() && !expects.contains(&entry.expect) {
            failures.push(format!(
                "{}: no state has the expectation {}: {line}",
                known::FILE,
                entry.expect
            ));
        }
    }
    let mut groups: Vec<&str> = run.iter().map(|s| s.group).collect();
    groups.sort_unstable();
    groups.dedup();
    for group in groups {
        failures.extend(files::stale(&plan.dir.join(group), &paths));
    }
    (failures, cells)
}

#[cfg(test)]
mod ledger_tests {
    use std::collections::BTreeMap;

    use systemprompt_ui_tour::Rule;
    use systemprompt_ui_tour::rules::{MinSize, OnePrimary};

    use super::super::known::ListedFailure;
    use super::unevaluated;

    #[test]
    fn a_cell_stopped_early_keeps_its_listed_rules_failing() {
        let rules = vec![
            Rule::MinSize(MinSize {
                within: None,
                min: 44,
            }),
            Rule::OnePrimary(OnePrimary {}),
        ];
        let listed: BTreeMap<ListedFailure, String> = [(
            ListedFailure {
                expect: "frame/a".to_owned(),
                rule: "min_size".to_owned(),
            },
            "line".to_owned(),
        )]
        .into();
        let kept = unevaluated(&rules, "frame/a", &listed);
        assert_eq!(kept.len(), 1);
        assert_eq!(kept[0].rule, "min_size");
        assert_eq!(unevaluated(&rules, "frame/b", &listed).len(), 0);
    }
}
