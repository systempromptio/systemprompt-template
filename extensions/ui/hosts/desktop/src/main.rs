//! Desktop host. With no scene or capture flag it is the live app: the
//! sign-in gate, then the signed-in instance's sessions, the conversation
//! streamed as it arrives, approvals and the model picker, restoring the
//! signed-in state and the window at the next launch. With --scene or a
//! headless capture flag it draws the hello view in a brand's theme. The
//! fixture states and the tours are the `harness-tour` binary
//! (hosts/desktop-tour).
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
//!   --data-root <dir> the live window keeps its sessions, accounts, window
//!                     and log under <dir> and runs beside any other process
//!                     of the app (no single instance, no tray): a scripted
//!                     copy that `harness login --stdin --data-root <dir>`
//!                     signed in (scripts/harness/walk)
//!   --drive <dir>     the live window writes where its named parts are to
//!                     <dir>/state.json and types what <dir>/commands.jsonl
//!                     asks for, for a test driver (live/drive.rs)
//! A window runs with reduced motion when started with
//! `HARNESS_REDUCE_MOTION=1` (`live/motion.rs`, the walk's `--reduce-motion`).
//!
//! On Windows the binary is a windowed program, so launching it opens no
//! console beside the window. The headless commands still write to a pipe or
//! a redirected file; an interactive console shows nothing, and the log file
//! carries what standard error would.
#![expect(
    clippy::print_stdout,
    clippy::print_stderr,
    reason = "the binary's command-line output and exit code"
)]
#![cfg_attr(windows, windows_subsystem = "windows")]

mod cli;
mod live_window;
mod start_failure;

use systemprompt_ui_views::components::theme::rune::{App, AppSpec};
use systemprompt_ui_views::components::theme::{UiTheme, install};
use systemprompt_ui_views::hello::{self, SIZE, State, TITLE};

use systemprompt_ui_desktop::headless::{self, Invocation, version};
use systemprompt_ui_desktop::platform;

use crate::cli::Cli;
use crate::start_failure::{HEADLESS, StartFailure, explained};

fn open(cli: Cli) -> Result<(), StartFailure> {
    let theme = UiTheme::embedded(cli.brand);
    install(theme);
    if cli.live() {
        return live_window::live(theme, cli.rune, cli.data_root, cli.drive);
    }
    App::new(AppSpec {
        fonts: theme.fonts(),
        families: theme.families(),
        scenes: hello::SCENES,
        ..AppSpec::new(TITLE, SIZE, State::default, hello::view)
    })
    .args(cli.rune)
    .run();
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
            println!(
                "{}",
                version::line(systemprompt_harness_brand::identity(), theme)
            );
            return;
        },
        Invocation::InfoPlist => {
            print!(
                "{}",
                platform::info_plist::render(systemprompt_harness_brand::identity())
            );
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
    let done = match open(cli) {
        Err(failure) if window_run => explained(&failure, own_root.as_deref()),
        done => done.map_err(|failure| failure.to_string()),
    };
    if let Err(e) = done {
        fail(e);
    }
}
