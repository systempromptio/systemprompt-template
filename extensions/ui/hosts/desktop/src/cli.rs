//! The host's own flags, read before the rest go to Rune's tooling parser.
//! The version, the plist and the headless subcommands are read before this,
//! from the first argument (`headless::invocation`).

use std::path::PathBuf;

use systemprompt_ui_views::components::theme::Embedded;

use systemprompt_ui_desktop::platform;

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Cli {
    pub brand: Embedded,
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

impl Cli {
    #[must_use]
    pub(crate) fn live(&self) -> bool {
        !self
            .rune
            .iter()
            .any(|a| a == "--scene" || a.starts_with("--scene="))
            && platform::is_window_run(&self.rune)
    }
}

pub(crate) fn parse(args: impl IntoIterator<Item = String>) -> Result<Cli, String> {
    let mut cli = Cli {
        brand: Embedded::Systemprompt,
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
            "--data-root" => cli.data_root = Some(PathBuf::from(value()?)),
            "--drive" => cli.drive = Some(PathBuf::from(value()?)),
            _ => cli.rune.push(arg),
        }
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
    fn the_bare_window_is_the_live_app_and_a_scene_or_capture_is_not() {
        assert!(parse(args(&[])).expect("parses").live());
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
