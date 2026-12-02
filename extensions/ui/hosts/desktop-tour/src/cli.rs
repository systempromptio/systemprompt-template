//! The tour host's flags, read before the rest go to Rune's tooling parser.

use std::path::PathBuf;

use systemprompt_ui_desktop_tour::tour::run::Mode;
use systemprompt_ui_desktop_tour::tour::{self};
use systemprompt_ui_views::components::theme::Embedded;

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Run {
    State(String),
    List,
    Tour(Mode),
    TourLive(PathBuf),
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Cli {
    pub run: Run,
    pub brand: Embedded,
    pub out: PathBuf,
    pub expect: PathBuf,
    pub groups: Vec<String>,
    pub jobs: usize,
    pub rune: Vec<String>,
}

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub(crate) enum CliError {
    #[error("--brand {0:?}: expected one of {known}", known = known_brands())]
    Brand(String),
    #[error("--jobs {0:?}: expected a whole number above 0")]
    Jobs(String),
    #[error("{0} needs a value")]
    Needs(String),
    #[error("--tour live needs --data-root <dir>, a data root a scripted copy signed in")]
    NoDataRoot,
    #[error("--tour {0:?}: expected check, update or live")]
    Mode(String),
    #[error("name --state <id>, --list or --tour <mode>")]
    NoRun,
    #[error("--state {0:?}: no such state (--list names them)")]
    NoState(String),
}

fn known_brands() -> String {
    Embedded::ALL
        .iter()
        .map(|b| b.id())
        .collect::<Vec<_>>()
        .join(", ")
}

fn brand(name: &str) -> Result<Embedded, CliError> {
    Embedded::from_id(name).ok_or_else(|| CliError::Brand(name.to_owned()))
}

fn jobs(n: &str) -> Result<usize, CliError> {
    n.parse::<usize>()
        .ok()
        .filter(|n| *n > 0)
        .ok_or_else(|| CliError::Jobs(n.to_owned()))
}

pub(crate) fn parse(args: impl IntoIterator<Item = String>) -> Result<Cli, CliError> {
    let mut run = None;
    let mut tour_mode = None;
    let mut data_root = None;
    let mut cli = Cli {
        run: Run::List,
        brand: Embedded::Systemprompt,
        out: PathBuf::from("target/tour/states"),
        expect: PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/tour")),
        groups: Vec::new(),
        jobs: std::thread::available_parallelism().map_or(1, usize::from),
        rune: Vec::new(),
    };
    let mut args = args.into_iter();
    while let Some(arg) = args.next() {
        if let Some(name) = arg.strip_prefix("--brand=") {
            cli.brand = brand(name)?;
            continue;
        }
        let mut value = || args.next().ok_or_else(|| CliError::Needs(arg.clone()));
        match arg.as_str() {
            "--brand" => cli.brand = brand(&value()?)?,
            "--state" => run = Some(Run::State(value()?)),
            "--list" => run = Some(Run::List),
            "--tour" => tour_mode = Some(value()?),
            "--out" => cli.out = PathBuf::from(value()?),
            "--expect" => cli.expect = PathBuf::from(value()?),
            "--group" => cli.groups.push(value()?),
            "--jobs" => cli.jobs = jobs(&value()?)?,
            "--data-root" => data_root = Some(PathBuf::from(value()?)),
            _ => cli.rune.push(arg),
        }
    }
    cli.run = match (tour_mode.as_deref(), run) {
        (Some("check"), _) => Run::Tour(Mode::Check),
        (Some("update"), _) => Run::Tour(Mode::Update),
        (Some("live"), _) => Run::TourLive(data_root.ok_or(CliError::NoDataRoot)?),
        (Some(other), _) => return Err(CliError::Mode(other.to_owned())),
        (None, Some(run)) => run,
        (None, None) => return Err(CliError::NoRun),
    };
    if let Run::State(id) = &cli.run {
        tour::find(id).ok_or_else(|| CliError::NoState(id.clone()))?;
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
        assert!(parse(args(&["--list", "--jobs", "0"])).is_err());
        assert_eq!(parse(args(&["--list"])).map(|c| c.run), Ok(Run::List));
        let state = parse(args(&["--state", "hello", "--snap", "a.png"])).expect("parses");
        assert_eq!(state.run, Run::State("hello".to_owned()));
        assert_eq!(state.rune, args(&["--snap", "a.png"]));
        assert!(parse(args(&["--state", "no-such-state"])).is_err());
        assert!(parse(args(&[])).is_err());
    }

    #[test]
    fn the_live_tour_names_its_data_root() {
        let cli = parse(args(&["--tour", "live", "--data-root", "/tmp/walk"])).expect("parses");
        assert_eq!(cli.run, Run::TourLive(PathBuf::from("/tmp/walk")));
        assert!(parse(args(&["--tour", "live"])).is_err());
    }
}
