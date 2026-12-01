//! Desktop host. With no tour or capture flag it is the live app: the
//! sign-in gate, then the signed-in instance's sessions, the conversation
//! streamed as it arrives, approvals and the model picker, restoring the
//! signed-in state and the window at the next launch. With --state or
//! --scene, or a headless capture flag, it draws the hello view or one state
//! of the tour from fixtures, in a brand's theme.
//!
//! Headless rendering is the main development and test path. The host reads
//! its own flags and hands the rest to Rune's tooling parser, so Rune's flags
//! at the pinned rev work as they do there, among them:
//!   --snap <png>          render offscreen, no window, to a PNG
//!   --tree <json>         write the element tree as JSON
//!   --settle              settle layout callbacks before the capture
//!   --size <W>x<H>        viewport size in points
//!   --scale <f>           device pixels per point (default 2)
//!   --theme dark|light    system appearance; the view follows it
//!   --script <json>       replay a timestamped input script
//!   --scene <name>        start from a named state
//! In first place only (`headless::invocation`):
//!   --version, -V     the build's name and version and the theme digest
//!                     (gate G9); a following --brand picks the theme
//!   --info-plist      the macOS bundle's Info.plist for this build
//!   login --stdin --instance <url> [--data-root <dir>]  sign in from a token
//!                     on standard input, no window
//!   run --workspace <dir> --prompt <text> ...  run a prompt to completion,
//!                     no window (core's usage text lists every flag; a
//!                     usage error exits 64)
//! The host's own:
//!   --brand systemprompt|graphite  the embedded theme (default systemprompt)
//!   --state <id>      open one tour state: its seed, its intents, and its
//!                     key presses as an input script
//!   --list            every state: id, group, row, size, screen, title
//!   --tour check|update  walk every state over the matrix in process
//!                     (scripts/ui/tour.sh --states-check)
//!   --tour live       with --data-root: start the live services on that
//!                     signed-in root with no window, tray or single
//!                     instance, and hold the live view's home, a session
//!                     mid-reply, the model picker, an approval and the
//!                     sign-in to the native bar; exits 1 on a violation
//!                     (just harness-tour-live)
//!   --group <name>    only that group's states (repeatable)
//!   --jobs <n>        tour worker threads (default: every core)
//!   --out <dir>       where the tour writes trees
//!   --expect <dir>    the expectations (default this crate's tour/)
//!   --data-root <dir> the live window keeps its sessions, accounts, window
//!                     and log under <dir> and runs beside any other process
//!                     of the app (no single instance, no tray): a scripted
//!                     copy that `harness login --stdin --data-root <dir>`
//!                     signed in (scripts/harness/walk)
//!   --drive <dir>     the live window writes where its named parts are to
//!                     <dir>/state.json and types what <dir>/commands.jsonl
//!                     asks for, for a test driver (live/drive.rs)
//! Rune's window tooling has no reduced-motion flag at this rev, so a window
//! or snapshot runs with full motion; the in-process tour covers both.
//!
//! On Windows the binary is a windowed program, so launching it opens no
//! console beside the window. The headless commands still write to a pipe or
//! a redirected file; an interactive console shows nothing, and the log file
//! carries what standard error would.

#![cfg_attr(windows, windows_subsystem = "windows")]

mod cli;
mod start_failure;

use std::sync::OnceLock;

use systemprompt_ui_tour::Script;
use systemprompt_ui_views::components::theme::rune::{App, AppSpec};
use systemprompt_ui_views::components::theme::{UiTheme, install};
use systemprompt_ui_views::hello::{self, SIZE, State, TITLE};

use systemprompt_ui_desktop::frame_app::{self, FrameApp, TourCell};
use systemprompt_ui_desktop::headless::{self, Invocation, version};
use systemprompt_ui_desktop::live::launch as live_app;
use systemprompt_ui_desktop::live::tour as live_tour;
use systemprompt_ui_desktop::live::view::title_bar;
use systemprompt_ui_desktop::platform;
use systemprompt_ui_desktop::tour::{self, Screen};

use crate::cli::{Cli, Run};
use crate::start_failure::{HEADLESS, StartFailure, explained};

static HELLO: OnceLock<&'static Script<State>> = OnceLock::new();
static FRAME: OnceLock<&'static Script<FrameApp>> = OnceLock::new();

fn hello_init() -> State {
    HELLO.get().map_or_else(State::default, |s| s.start())
}

// Why: a seed reads the cell it is drawn in (the drawer starts shut on a
// compact window), so a window names its brand and width as a tour cell does.
static CELL: OnceLock<TourCell> = OnceLock::new();

fn frame_init() -> FrameApp {
    let start = || {
        FRAME
            .get()
            .map_or_else(frame_app::seed::project, |s| s.start())
    };
    CELL.get()
        .map_or_else(start, |cell| frame_app::with_cell(*cell, start))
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
fn presses<S>(id: &str, script: &Script<S>, rune: &mut Vec<String>) -> Result<(), String> {
    if !script.window_ready() {
        return Err(format!(
            "--state {id:?}: an intent follows a key press, so only the in-process tour reaches it"
        ));
    }
    if !script.has_presses() || rune.iter().any(|a| a == "--script") {
        return Ok(());
    }
    let path = std::env::temp_dir().join(format!(
        "systemprompt-ui-desktop-{id}-{}.json",
        std::process::id()
    ));
    script.write_presses(&path).map_err(|e| e.to_string())?;
    rune.extend(["--script".to_owned(), path.display().to_string()]);
    Ok(())
}

fn launch<S: 'static>(theme: &'static UiTheme, rune: Vec<String>, spec: AppSpec<S>) {
    App::new(AppSpec {
        fonts: theme.fonts(),
        families: theme.families(),
        ..spec
    })
    .args(rune)
    .run();
}

// Why: the platform layer wraps the live app: the display server, the log,
// the TLS provider and the single instance before anything starts, the
// native window and renderer, the tray, and the run with its X11 retry.
fn live(
    theme: &'static UiTheme,
    rune: Vec<String>,
    data_root: Option<std::path::PathBuf>,
    drive: Option<std::path::PathBuf>,
) -> Result<(), StartFailure> {
    let identity = systemprompt_harness_brand::identity();
    let session = match platform::before_window(identity, data_root.as_deref()) {
        platform::WindowStart::Relaunched(code) => std::process::exit(code),
        platform::WindowStart::AlreadyRunning => return Ok(()),
        platform::WindowStart::Primary(session) => session,
    };
    let (request, rune) = live_app::launch_request(identity.scheme(), rune);
    // Why: a copy on its own data root is a second process of the app, so
    // it adds no second tray item beside the installed one's.
    let own_root = data_root.is_some();
    let (app, stopper) =
        live_app::open(theme, rune, &request, data_root, drive.is_some()).map_err(StartFailure::Data)?;
    if let Some(dir) = &drive {
        systemprompt_ui_desktop::live::drive::start(dir, app.handle())
            .map_err(|e| StartFailure::Driver(e.to_string()))?;
    }
    let menus = systemprompt_ui_desktop::live::palette::menu_items();
    let app = platform::window(app, theme, title_bar(theme), menus);
    let tray = if own_root {
        None
    } else {
        platform::tray(identity, app.handle(), live_app::new_session)
    };
    let ran = platform::run(app, session);
    drop(tray);
    stopper.stop();
    ran.map_err(StartFailure::Window)
}

fn open(mut cli: Cli) -> Result<(), StartFailure> {
    let theme = UiTheme::embedded(cli.brand);
    install(theme);
    if cli.live() {
        return live(theme, cli.rune, cli.data_root, cli.drive);
    }
    let Some(state) = cli.state.as_deref().and_then(tour::find) else {
        let spec = AppSpec::new(TITLE, SIZE, hello_init, hello::view);
        launch(
            theme,
            cli.rune,
            AppSpec {
                scenes: hello::SCENES,
                ..spec
            },
        );
        return Ok(());
    };
    let size = state.regular();
    match state.script {
        Screen::Hello(script) => {
            presses(state.id, script, &mut cli.rune).map_err(StartFailure::Arguments)?;
            HELLO.set(script).map_err(|_| StartFailure::Arguments("launched twice".to_owned()))?;
            let spec = AppSpec::new(TITLE, size, hello_init, hello::view);
            launch(
                theme,
                cli.rune,
                AppSpec {
                    scenes: hello::SCENES,
                    ..spec
                },
            );
        },
        Screen::Frame(script) => {
            presses(state.id, script, &mut cli.rune).map_err(StartFailure::Arguments)?;
            FRAME.set(script).map_err(|_| StartFailure::Arguments("launched twice".to_owned()))?;
            let cell = TourCell {
                brand: cli.brand,
                width: window_width(&cli.rune, size.0),
            };
            CELL.set(cell).map_err(|_| StartFailure::Arguments("launched twice".to_owned()))?;
            launch(
                theme,
                cli.rune,
                AppSpec::new(TITLE, size, frame_init, frame_app::view),
            );
        },
    }
    Ok(())
}

fn tour_run(cli: &Cli, mode: tour::run::Mode) -> Result<(), String> {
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
        return Err(format!(
            "ui-tour: {} failed assertions over {cells} state cells",
            failures.len()
        ));
    }
    let states = tour::states()
        .filter(|s| cli.groups.is_empty() || cli.groups.iter().any(|g| g == s.group))
        .count();
    println!("ui-tour: {states} states, {cells} cells, every tree assertion holds");
    Ok(())
}

// Why: a violation exits 1, apart from a run that could not start (2).
fn tour_live(cli: &Cli) -> Result<(), String> {
    let root = cli
        .data_root
        .as_deref()
        .ok_or_else(|| "--tour live needs --data-root <dir>".to_owned())?;
    install(UiTheme::embedded(cli.brand));
    let observed = live_tour::observe(root)?;
    let broken = live_tour::hold(&observed, cli.brand);
    for violation in &broken {
        eprintln!("ui-tour live: FAIL {violation}");
    }
    if !broken.is_empty() {
        eprintln!("ui-tour live: {} violations of the native bar", broken.len());
        std::process::exit(1);
    }
    println!(
        "ui-tour live: {} scenes, {} cells each, the native bar holds",
        live_tour::SCENES.len(),
        live_tour::cells(cli.brand).len()
    );
    Ok(())
}

fn main() {
    let fail = |error: String| -> ! {
        eprintln!("{error}");
        std::process::exit(2)
    };
    let args: Vec<String> = std::env::args().skip(1).collect();
    match headless::invocation(args.clone()) {
        Invocation::Command(command) => {
            std::process::exit(i32::from(headless::execute(command).code()))
        },
        Invocation::Version => {
            let cli = cli::parse(args.into_iter().skip(1)).unwrap_or_else(|e| fail(e));
            let theme = UiTheme::embedded(cli.brand);
            println!("{}", version::line(systemprompt_harness_brand::identity(), theme));
            return;
        },
        Invocation::InfoPlist => {
            print!("{}", platform::info_plist::render(systemprompt_harness_brand::identity()));
            return;
        },
        Invocation::Window => {},
    }
    let headless = args.iter().any(|a| HEADLESS.contains(&a.as_str()));
    let cli = match cli::parse(args) {
        Ok(cli) => cli,
        Err(e) if headless => fail(e),
        Err(e) => {
            let _log = platform::before_command(systemprompt_harness_brand::identity());
            explained(&StartFailure::Arguments(e), None)
        },
    };
    let window_run = !headless && platform::is_window_run(&cli.rune);
    let own_root = cli.data_root.clone();
    let done = match cli.run {
        Run::List => {
            for s in tour::states() {
                let (w, h) = s.regular();
                let row = s.row.unwrap_or("-");
                println!(
                    "{}\t{}\t{row}\t{w}x{h}\t{}\t{}",
                    s.id, s.group, s.screen, s.title
                );
            }
            Ok(())
        },
        Run::Tour(mode) => tour_run(&cli, mode),
        Run::TourLive => tour_live(&cli),
        Run::Window if window_run => match open(cli) {
            Err(failure) => explained(&failure, own_root.as_deref()),
            Ok(()) => Ok(()),
        },
        Run::Window => open(cli).map_err(|failure| failure.to_string()),
    };
    if let Err(e) = done {
        fail(e);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_window_takes_its_width_from_rune_size() {
        let rune = |a: &[&str]| a.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
        assert!((window_width(&rune(&["--size", "390x844"]), 1120.0) - 390.0).abs() < f32::EPSILON);
        assert!((window_width(&rune(&["--theme", "dark"]), 1120.0) - 1120.0).abs() < f32::EPSILON);
    }

    #[test]
    fn every_state_is_registered_once_and_runs_somewhere() {
        let mut ids: Vec<&str> = tour::states().map(|s| s.id).collect();
        let all = ids.len();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), all);
        assert!(tour::states().all(|s| !s.schemes.is_empty()));
    }
}
