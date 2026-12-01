//! The host's own flags, read before the rest go to Rune's tooling parser.
//! The version, the plist and the headless subcommands are read before this,
//! from the first argument (`headless::invocation`).

use std::path::PathBuf;

use systemprompt_ui_views::components::theme::Embedded;

use systemprompt_ui_desktop::tour::run::Mode;
use systemprompt_ui_desktop::{platform, tour};

#[derive(Debug, PartialEq, Eq)]
pub enum Run {
    Window,
    List,
    Tour(Mode),
    // Why: the live window over a signed-in data root (`--tour live`).
    TourLive,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Cli {
    pub run: Run,
    pub brand: Embedded,
    pub state: Option<String>,
    pub out: PathBuf,
    pub expect: PathBuf,
    pub groups: Vec<String>,
    pub jobs: usize,
    pub data_root: Option<PathBuf>,
    pub drive: Option<PathBuf>,
    pub rune: Vec<String>,
}

fn brand(name: &str) -> Result<Embedded, String> {
    Embedded::from_id(name).ok_or_else(|| {
        let known: Vec<&str> = Embedded::ALL.iter().map(|b| b.id()).collect();
        format!("--brand {name:?}: expected one of {}", known.join(", "))
    })
}

fn tour(name: &str) -> Result<Run, String> {
    match name {
        "check" => Ok(Run::Tour(Mode::Check)),
        "update" => Ok(Run::Tour(Mode::Update)),
        "live" => Ok(Run::TourLive),
        _ => Err(format!("--tour {name:?}: expected check, update or live")),
    }
}

fn jobs(n: &str) -> Result<usize, String> {
    n.parse::<usize>()
        .ok()
        .filter(|n| *n > 0)
        .ok_or_else(|| format!("--jobs {n:?}: expected a whole number above 0"))
}

impl Cli {
    // Why: the live app is the default window. A tour state, a named scene
    // or a headless capture keeps the fixture host, which needs no instance.
    #[must_use]
    pub fn live(&self) -> bool {
        self.state.is_none()
            && !self
                .rune
                .iter()
                .any(|a| a == "--scene" || a.starts_with("--scene="))
            && platform::is_window_run(&self.rune)
    }
}

pub fn parse(args: impl IntoIterator<Item = String>) -> Result<Cli, String> {
    let mut cli = Cli {
        run: Run::Window,
        brand: Embedded::Systemprompt,
        state: None,
        out: PathBuf::from("target/tour/states"),
        expect: PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/tour")),
        groups: Vec::new(),
        jobs: std::thread::available_parallelism().map_or(1, usize::from),
        data_root: None,
        drive: None,
        rune: Vec::new(),
    };
    let mut args = args.into_iter();
    while let Some(arg) = args.next() {
        if let Some(name) = arg.strip_prefix("--brand=") {
            cli.brand = brand(name)?;
            continue;
        }
        let mut value = || args.next().ok_or_else(|| format!("{arg} needs a value"));
        match arg.as_str() {
            "--brand" => cli.brand = brand(&value()?)?,
            "--state" => cli.state = Some(value()?),
            "--list" => cli.run = Run::List,
            "--tour" => cli.run = tour(&value()?)?,
            "--out" => cli.out = PathBuf::from(value()?),
            "--expect" => cli.expect = PathBuf::from(value()?),
            "--group" => cli.groups.push(value()?),
            "--jobs" => cli.jobs = jobs(&value()?)?,
            "--data-root" => cli.data_root = Some(PathBuf::from(value()?)),
            "--drive" => cli.drive = Some(PathBuf::from(value()?)),
            _ => cli.rune.push(arg),
        }
    }
    if cli.run == Run::TourLive && cli.data_root.is_none() {
        return Err(
            "--tour live needs --data-root <dir>, a data root a scripted copy signed in".to_owned(),
        );
    }
    if let Some(id) = &cli.state {
        tour::find(id)
            .ok_or_else(|| format!("--state {id:?}: no such state (--list names them)"))?;
    }
    Ok(cli)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| (*s).to_owned()).collect()
    }

    #[test]
    fn brand_flags_are_the_hosts_and_the_rest_go_to_rune() {
        let cli = parse(args(&[
            "--brand", "graphite", "--theme", "light", "--snap", "a.png",
        ]))
        .expect("parses");
        assert_eq!(cli.brand, Embedded::Graphite);
        assert_eq!(cli.rune, args(&["--theme", "light", "--snap", "a.png"]));
        assert_eq!(
            parse(args(&["--brand=systemprompt"])).map(|c| c.brand),
            Ok(Embedded::Systemprompt)
        );
        assert!(parse(args(&["--brand", "nope"])).is_err());
        assert!(parse(args(&["--brand"])).is_err());
    }

    #[test]
    fn tour_flags_name_a_mode_and_a_known_state() {
        let cli =
            parse(args(&["--tour", "update", "--out", "o", "--expect", "e"])).expect("parses");
        assert_eq!(cli.run, Run::Tour(Mode::Update));
        assert_eq!(
            (cli.out, cli.expect),
            (PathBuf::from("o"), PathBuf::from("e"))
        );
        assert!(parse(args(&["--tour", "maybe"])).is_err());
        let some = parse(args(&[
            "--tour", "check", "--group", "frame", "--jobs", "3",
        ]))
        .expect("parses");
        assert_eq!((some.groups, some.jobs), (vec!["frame".to_owned()], 3));
        assert!(parse(args(&["--jobs", "0"])).is_err());
        assert_eq!(parse(args(&["--list"])).map(|c| c.run), Ok(Run::List));
        let state = parse(args(&["--state", "hello", "--snap", "a.png"])).expect("parses");
        assert_eq!(state.state.as_deref(), Some("hello"));
        assert_eq!(state.rune, args(&["--snap", "a.png"]));
        assert!(parse(args(&["--state", "no-such-state"])).is_err());
    }

    #[test]
    fn the_live_tour_names_its_data_root() {
        let cli = parse(args(&["--tour", "live", "--data-root", "/tmp/walk"])).expect("parses");
        assert_eq!(cli.run, Run::TourLive);
        assert_eq!(cli.data_root, Some(PathBuf::from("/tmp/walk")));
        assert!(parse(args(&["--tour", "live"])).is_err());
    }

    #[test]
    fn the_bare_window_is_the_live_app_and_the_tour_paths_are_not() {
        assert!(parse(args(&[])).expect("parses").live());
        assert!(!parse(args(&["--state", "hello"])).expect("parses").live());
        assert!(!parse(args(&["--scene", "dark"])).expect("parses").live());
        assert!(!parse(args(&["--snap", "a.png"])).expect("parses").live());
    }

    #[test]
    fn a_data_root_and_a_drive_directory_are_the_hosts_and_keep_the_live_app() {
        let cli = parse(args(&[
            "--data-root",
            "/tmp/walk",
            "--drive",
            "/tmp/walk/drive",
            "--size",
            "1200x800",
        ]))
        .expect("parses");
        assert_eq!(cli.data_root, Some(PathBuf::from("/tmp/walk")));
        assert_eq!(cli.drive, Some(PathBuf::from("/tmp/walk/drive")));
        assert_eq!(cli.rune, args(&["--size", "1200x800"]));
        assert!(cli.live());
        assert!(parse(args(&["--data-root"])).is_err());
    }
}
