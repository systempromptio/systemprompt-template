//! Command line: `generate` (the default), `--check`, `--version`, and
//! the directories each reads or writes.

use std::path::PathBuf;

use crate::error::Error;

pub const USAGE: &str = "usage: themegen [generate|--check|--version] [--theme ID] \
[--theme-dir DIR] [--out-root DIR] [--web-root DIR]";

// Why: the web and the phones draw one brand; graphite is the desktop's.
const DEFAULT_THEME: &str = "systemprompt";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Generate,
    Check,
    Version,
    Help,
}

#[derive(Debug, Clone)]
pub struct Args {
    pub mode: Mode,
    pub theme: String,
    pub theme_dir: PathBuf,
    pub out_root: PathBuf,
    pub web_root: PathBuf,
}

fn ui_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

impl Args {
    pub fn parse(args: impl IntoIterator<Item = String>) -> Result<Self, Error> {
        let mut mode = Mode::Generate;
        let mut theme = DEFAULT_THEME.to_owned();
        let mut theme_dir = ui_dir().join("themes");
        let mut out_root = ui_dir().join("generated");
        let mut web_root: Option<PathBuf> = None;
        let mut args = args.into_iter();
        while let Some(arg) = args.next() {
            let mut value = |flag: &str| {
                args.next()
                    .ok_or_else(|| Error::Usage(format!("{flag} needs a value\n{USAGE}")))
            };
            match arg.as_str() {
                "generate" => mode = Mode::Generate,
                "--check" => mode = Mode::Check,
                "--version" | "-V" => mode = Mode::Version,
                "--help" | "-h" => mode = Mode::Help,
                "--theme" => theme = value("--theme")?,
                "--theme-dir" => theme_dir = PathBuf::from(value("--theme-dir")?),
                "--out-root" => out_root = PathBuf::from(value("--out-root")?),
                "--web-root" => web_root = Some(PathBuf::from(value("--web-root")?)),
                other => return Err(Error::Usage(format!("unknown argument {other}\n{USAGE}"))),
            }
        }
        // Why: until the web cut-over the web files are staged beside the
        // phone outputs; after it, --web-root names storage/files/css.
        let web_root = web_root.unwrap_or_else(|| out_root.join("web"));
        Ok(Self {
            mode,
            theme,
            theme_dir,
            out_root,
            web_root,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(list: &[&str]) -> Result<Args, Error> {
        Args::parse(list.iter().map(|s| (*s).to_owned()))
    }

    #[test]
    fn web_root_follows_out_root_unless_named() -> Result<(), Error> {
        let args = parse(&["--check", "--out-root", "/x"])?;
        assert_eq!(args.mode, Mode::Check);
        assert_eq!(args.web_root, PathBuf::from("/x/web"));
        let args = parse(&["--out-root", "/x", "--web-root", "/w"])?;
        assert_eq!(args.mode, Mode::Generate);
        assert_eq!(args.web_root, PathBuf::from("/w"));
        Ok(())
    }

    #[test]
    fn unknown_argument_is_refused() {
        assert!(parse(&["--bogus"]).is_err());
        assert!(parse(&["--theme"]).is_err());
    }
}
