//! The desktop tour host, `harness-tour`: the desktop's fixture states and
//! its tours, apart from the shipped `harness` binary. Its own flags:
//!   --brand systemprompt|graphite  the embedded theme (default systemprompt)
//!   --state <id>      open one tour state: its seed, its intents, and its
//!                     key presses as an input script
//!   --list            every state: id, group, row, size, screen, title
//!   --tour check|update  walk every state over the matrix in process
//!                     (scripts/ui/tour.sh --states-check)
//!   --tour live       with --data-root: start the live services on that
//!                     signed-in root with no window, tray or single
//!                     instance, and hold the live view's scenes to the
//!                     native bar; exits 1 on a violation
//!   --group <name>    only that group's states (repeatable)
//!   --jobs <n>        tour worker threads (default: every core)
//!   --out <dir>       where the tour writes trees
//!   --expect <dir>    the expectations (default this crate's tour/)
//!   --data-root <dir> the signed-in data root `--tour live` reads
//! Every other flag goes to Rune's tooling parser (--snap, --tree, --settle,
//! --size, --theme, --script).
#![expect(
    clippy::print_stdout,
    clippy::print_stderr,
    clippy::exit,
    reason = "the binary's command-line output and exit code"
)]

mod cli;

use std::sync::OnceLock;

use systemprompt_ui_desktop::live::{LiveApp, view as live_view};
use systemprompt_ui_desktop_tour::frame_app::{self, FrameApp, TourCell};
use systemprompt_ui_desktop_tour::live::{self as live_tour, SceneError};
use systemprompt_ui_desktop_tour::tour::run::Mode;
use systemprompt_ui_desktop_tour::tour::{self, Screen, TourState};
use systemprompt_ui_tour::{Script, TourError};
use systemprompt_ui_views::components::theme::rune::{App, AppSpec};
use systemprompt_ui_views::components::theme::{Embedded, UiTheme, install};
use systemprompt_ui_views::hello::{self, State, TITLE};

use crate::cli::{Cli, CliError, Run, parse};

// Why: 2026-12-01 13:00 UTC; the tour runs under TZ=UTC (scripts/ui/tour.sh).
const TOUR_NOW: i64 = 1796130000;

#[derive(Debug, thiserror::Error)]
enum RunError {
    #[error(transparent)]
    Cli(#[from] CliError),
    #[error("--state {0:?}: an intent follows a key press, so only the in-process tour reaches it")]
    PressFirst(String),
    #[error("the state's key presses could not be written: {0}")]
    Presses(#[from] TourError),
    #[error("launched twice")]
    Twice,
    #[error("ui-tour: {failed} failed assertions over {cells} state cells")]
    Failed { failed: usize, cells: usize },
    #[error(transparent)]
    Live(#[from] SceneError),
}

static HELLO: OnceLock<&'static Script<State>> = OnceLock::new();
static FRAME: OnceLock<&'static Script<FrameApp>> = OnceLock::new();
static LIVE: OnceLock<&'static Script<LiveApp>> = OnceLock::new();
// Why: a seed reads the cell it is drawn in (the drawer starts shut on a
// compact window), so a window names its brand and width as a tour cell does.
static CELL: OnceLock<TourCell> = OnceLock::new();

fn hello_init() -> State {
    HELLO.get().map_or_else(State::default, |s| s.start())
}

fn frame_init() -> FrameApp {
    let start = || {
        FRAME
            .get()
            .map_or_else(frame_app::seed::project, |s| s.start())
    };
    CELL.get()
        .map_or_else(start, |cell| frame_app::with_cell(*cell, start))
}

// Why: a page state's seed always draws; with none set the window opens on
// the first page, so a stray launch still shows a page.
fn live_init() -> LiveApp {
    LIVE.get()
        .map_or_else(live_tour::pictures::settings_account, |s| s.start())
}

// Why: Rune's --size names the window in points; without it the state's
// own regular size is the window.
fn window_width(rune: &[String], regular: f32) -> f32 {
    rune.iter()
        .position(|a| a == "--size")
        .and_then(|i| rune.get(i + 1))
        .and_then(|size| size.split('x').next())
        .and_then(|w| w.parse().ok())
        .unwrap_or(regular)
}

// Why: a state's key presses reach a window as a Rune input script, so the
// PNG shows what the in-process tour checked; its intents ran in init.
fn presses<S>(id: &str, script: &Script<S>, rune: &mut Vec<String>) -> Result<(), RunError> {
    if !script.window_ready() {
        return Err(RunError::PressFirst(id.to_owned()));
    }
    if !script.has_presses() || rune.iter().any(|a| a == "--script") {
        return Ok(());
    }
    let path = std::env::temp_dir().join(format!(
        "systemprompt-ui-desktop-{id}-{}.json",
        std::process::id()
    ));
    script.write_presses(&path)?;
    rune.extend(["--script".to_owned(), path.display().to_string()]);
    Ok(())
}

fn launch<S: 'static>(theme: &'static UiTheme, rune: Vec<String>, spec: &AppSpec<S>) {
    App::new(AppSpec {
        fonts: theme.fonts(),
        families: theme.families(),
        ..*spec
    })
    .args(rune)
    .run();
}

fn open(state: &TourState, brand: Embedded, mut rune: Vec<String>) -> Result<(), RunError> {
    let theme = UiTheme::embedded(brand);
    install(theme);
    let size = state.regular();
    match state.script {
        Screen::Hello(script) => {
            presses(state.id, script, &mut rune)?;
            HELLO.set(script).map_err(|_twice| RunError::Twice)?;
            let spec = AppSpec::new(TITLE, size, hello_init, hello::view);
            launch(
                theme,
                rune,
                &AppSpec {
                    scenes: hello::SCENES,
                    ..spec
                },
            );
        },
        Screen::Frame(script) => {
            presses(state.id, script, &mut rune)?;
            FRAME.set(script).map_err(|_twice| RunError::Twice)?;
            CELL.set(TourCell {
                brand,
                width: window_width(&rune, size.0),
            })
            .map_err(|_twice| RunError::Twice)?;
            launch(
                theme,
                rune,
                &AppSpec::new(TITLE, size, frame_init, frame_app::view),
            );
        },
        Screen::Live(script) => {
            presses(state.id, script, &mut rune)?;
            LIVE.set(script).map_err(|_twice| RunError::Twice)?;
            launch(
                theme,
                rune,
                &AppSpec::new(TITLE, size, live_init, live_view::view),
            );
        },
    }
    Ok(())
}

fn tour_run(cli: &Cli, mode: Mode) -> Result<(), RunError> {
    let plan = tour::run::Plan {
        mode,
        out: &cli.out,
        dir: &cli.expect,
        groups: &cli.groups,
        jobs: cli.jobs,
    };
    let (failures, cells) = tour::run::run(&plan);
    for failure in &failures {
        eprintln!("ui-tour: FAIL {failure}");
    }
    if !failures.is_empty() {
        return Err(RunError::Failed {
            failed: failures.len(),
            cells,
        });
    }
    let states = tour::all()
        .filter(|s| cli.groups.is_empty() || cli.groups.iter().any(|g| g == s.group))
        .count();
    println!("ui-tour: {states} states, {cells} cells, every tree assertion holds");
    Ok(())
}

// Why: a violation exits 1, apart from a run that could not start (2).
fn tour_live(root: &std::path::Path, brand: Embedded) -> Result<(), RunError> {
    install(UiTheme::embedded(brand));
    let observed = live_tour::observe(root)?;
    let broken = live_tour::hold(&observed, brand);
    for violation in &broken {
        eprintln!("ui-tour live: FAIL {violation}");
    }
    if !broken.is_empty() {
        eprintln!(
            "ui-tour live: {} violations of the native bar",
            broken.len()
        );
        std::process::exit(1);
    }
    println!(
        "ui-tour live: {} scenes, {} cells each, the native bar holds",
        live_tour::SCENES.len(),
        live_tour::cells(brand).len()
    );
    Ok(())
}

fn main() {
    if let Some(at) = chrono::DateTime::from_timestamp(TOUR_NOW, 0) {
        systemprompt_ui_desktop::clock::pin(at);
    }
    let done = parse(std::env::args().skip(1))
        .map_err(RunError::from)
        .and_then(|cli| match &cli.run {
            Run::List => {
                for s in tour::all() {
                    let (w, h) = s.regular();
                    let row = s.row.unwrap_or("-");
                    println!(
                        "{}\t{}\t{row}\t{w}x{h}\t{}\t{}",
                        s.id, s.group, s.screen, s.title
                    );
                }
                Ok(())
            },
            Run::Tour(mode) => tour_run(&cli, *mode),
            Run::TourLive(root) => tour_live(root, cli.brand),
            Run::State(id) => match tour::find(id) {
                Some(state) => open(state, cli.brand, cli.rune),
                None => Err(CliError::NoState(id.clone()).into()),
            },
        });
    if let Err(e) = done {
        eprintln!("{e}");
        std::process::exit(2);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| (*s).to_owned()).collect()
    }

    #[test]
    fn a_window_takes_its_width_from_rune_size() {
        assert!((window_width(&args(&["--size", "390x844"]), 1120.0) - 390.0).abs() < f32::EPSILON);
        assert!((window_width(&args(&["--theme", "dark"]), 1120.0) - 1120.0).abs() < f32::EPSILON);
    }

    #[test]
    fn every_state_is_registered_once_and_runs_somewhere() {
        let mut ids: Vec<&str> = tour::all().map(|s| s.id).collect();
        let all = ids.len();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), all);
        assert!(tour::all().all(|s| !s.schemes.is_empty()));
    }
}
