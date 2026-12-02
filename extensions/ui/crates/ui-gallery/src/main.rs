//! The component gallery. With no flags it opens a window listing every
//! story. Its own flags, read before the rest go to Rune's tooling parser:
//!   --scene <story-id>    render one story alone (with --snap, --tree, ...)
//!   --brand <id>          systemprompt (default) or graphite
//!   --list                print every story id, its Tab presses and title
//!   --tour check|update   walk every story over every scheme and brand in
//!                         process and check (or rewrite) the expectations
//!   --out <dir>           where the tour writes trees (default target/tour)
//!   --expect <dir>        the expectations (default this crate's expect/)
#![expect(
    clippy::print_stdout,
    clippy::print_stderr,
    reason = "the binary's command-line output and exit code"
)]

use std::path::PathBuf;
use std::sync::OnceLock;

use serde::Serialize;
use systemprompt_ui_components::theme::rune::{App, AppSpec};
use systemprompt_ui_components::theme::{Embedded, UiTheme, install};
use systemprompt_ui_gallery::story::Gallery;
use systemprompt_ui_gallery::tour::{self, Mode};
use systemprompt_ui_gallery::{SIZE, all, app, find};
use systemprompt_ui_tour::TourError;
use systemprompt_ui_tour::cell::BRAND_SCHEME;

#[derive(Debug, PartialEq, Eq)]
enum Run {
    Window,
    List,
    Tour(Mode),
}

#[derive(Debug, PartialEq, Eq)]
struct Cli {
    run: Run,
    brand: Embedded,
    scene: Option<String>,
    out: PathBuf,
    expect: PathBuf,
    rune: Vec<String>,
}

fn brand(name: &str) -> Result<Embedded, String> {
    Embedded::from_id(name).ok_or_else(|| {
        let known: Vec<&str> = Embedded::ALL.iter().map(|b| b.id()).collect();
        format!("--brand {name:?}: expected one of {}", known.join(", "))
    })
}

fn mode(name: &str) -> Result<Mode, String> {
    match name {
        "check" => Ok(Mode::Check),
        "update" => Ok(Mode::Update),
        _ => Err(format!("--tour {name:?}: expected check or update")),
    }
}

fn parse(args: impl IntoIterator<Item = String>) -> Result<Cli, String> {
    let mut cli = Cli {
        run: Run::Window,
        brand: Embedded::Systemprompt,
        scene: None,
        out: PathBuf::from("target/tour"),
        expect: PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/expect")),
        rune: Vec::new(),
    };
    let mut args = args.into_iter();
    while let Some(arg) = args.next() {
        let mut value = || args.next().ok_or_else(|| format!("{arg} needs a value"));
        match arg.as_str() {
            "--brand" => cli.brand = brand(&value()?)?,
            "--scene" => cli.scene = Some(value()?),
            "--list" => cli.run = Run::List,
            "--tour" => cli.run = Run::Tour(mode(&value()?)?),
            "--out" => cli.out = PathBuf::from(value()?),
            "--expect" => cli.expect = PathBuf::from(value()?),
            _ => cli.rune.push(arg),
        }
    }
    if let Some(id) = &cli.scene {
        find(id).ok_or_else(|| format!("--scene {id:?}: no such story (--list names them)"))?;
    }
    Ok(cli)
}

#[derive(Serialize)]
struct ScriptKey {
    t: f64,
    #[serde(rename = "type")]
    kind: &'static str,
    name: &'static str,
}

// Why: a state only real keyboard focus shows (a focused row) is reached by
// Tab presses; the window gets them as a Rune input script so the PNG and
// the in-process tree show the same state.
fn tab_script(id: &str, tabs: u8) -> Result<PathBuf, TourError> {
    let events: Vec<ScriptKey> = (1..=tabs)
        .map(|i| ScriptKey {
            t: 0.1 * f64::from(i),
            kind: "key",
            name: "Tab",
        })
        .collect();
    let path = std::env::temp_dir().join(format!(
        "systemprompt-ui-gallery-{}-{}.json",
        id.replace('/', "-"),
        std::process::id()
    ));
    let text = serde_json::to_string(&events).map_err(TourError::json(&path))?;
    std::fs::write(&path, text).map_err(TourError::io(&path))?;
    Ok(path)
}

static LAUNCH: OnceLock<(Option<usize>, Embedded, bool)> = OnceLock::new();

fn init() -> Gallery {
    let (story, brand, browsing) =
        LAUNCH
            .get()
            .copied()
            .unwrap_or((None, Embedded::Systemprompt, true));
    Gallery::new(story, brand, browsing)
}

#[expect(
    clippy::map_err_ignore,
    reason = "OnceLock::set hands back the rejected value, not a cause"
)]
fn open(mut cli: Cli) -> Result<(), String> {
    let scene = cli.scene.as_deref().and_then(find);
    if let Some((_, story)) = scene
        && story.tabs > 0
        && !cli.rune.iter().any(|a| a == "--script")
    {
        let script = tab_script(story.id, story.tabs).map_err(|e| e.to_string())?;
        cli.rune
            .extend(["--script".to_owned(), script.display().to_string()]);
    }
    LAUNCH
        .set((scene.map(|(i, _)| i), cli.brand, scene.is_none()))
        .map_err(|_| "launched twice".to_owned())?;
    let theme = UiTheme::embedded(cli.brand);
    install(theme);
    App::new(AppSpec::<Gallery> {
        fonts: theme.fonts(),
        families: theme.families(),
        ..AppSpec::new(app::TITLE, SIZE, init, app::view)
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
    let cli = parse(std::env::args().skip(1)).unwrap_or_else(|e| fail(e));
    match cli.run {
        Run::List => {
            for story in all() {
                println!("{}\t{}\t{}", story.id, story.tabs, story.title);
            }
        },
        Run::Tour(mode) => {
            let failures = tour::run(mode, &cli.out, &cli.expect);
            let cells = all().len() * BRAND_SCHEME.len();
            for failure in &failures {
                eprintln!("ui-tour: FAIL {failure}");
            }
            if !failures.is_empty() {
                fail(format!(
                    "ui-tour: {} of {cells} cells failed",
                    failures.len()
                ));
            }
            println!(
                "ui-tour: {} stories, {cells} cells, every tree assertion holds",
                all().len()
            );
        },
        Run::Window => open(cli).unwrap_or_else(|e| fail(e)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| (*s).to_owned()).collect()
    }

    #[test]
    fn gallery_flags_are_its_own_and_the_rest_go_to_rune() {
        let cli = parse(args(&[
            "--scene",
            "button/busy",
            "--brand",
            "graphite",
            "--snap",
            "a.png",
        ]))
        .expect("parses");
        assert_eq!(cli.scene.as_deref(), Some("button/busy"));
        assert_eq!(cli.brand, Embedded::Graphite);
        assert_eq!(cli.rune, args(&["--snap", "a.png"]));
        assert_eq!(
            parse(args(&["--tour", "check"])).map(|c| c.run),
            Ok(Run::Tour(Mode::Check))
        );
        assert!(parse(args(&["--scene", "nope/none"])).is_err());
        assert!(parse(args(&["--tour", "maybe"])).is_err());
        assert!(parse(args(&["--brand"])).is_err());
    }

    #[test]
    fn story_ids_are_unique_and_name_their_component() {
        let mut ids: Vec<&str> = all().iter().map(|s| s.id).collect();
        assert!(ids.iter().all(|id| {
            id.split_once('/')
                .is_some_and(|(c, s)| !c.is_empty() && !s.is_empty())
        }));
        ids.sort_unstable();
        let before = ids.len();
        ids.dedup();
        assert_eq!(before, ids.len(), "a story id is repeated");
    }
}
