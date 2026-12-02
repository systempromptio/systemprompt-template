//! What the binary does before (or instead of) a window:
//!
//! the version line, the macOS bundle's `Info.plist`, and the headless
//! subcommands (`harness login --stdin`, `harness run`) that sign in and run a
//! prompt with no window, over the same data root the live app keeps, so a
//! sign-in made by `login` is the window's and a `run` session appears in its
//! session list.
//!
//! Also the parser of the links the app's URL scheme carries.
//!
//! Only the first argument decides: `--version` or `-V`, `--info-plist`, or
//! `run` / `login` exactly. Anything else, nothing included, is the window
//! (or a tour or capture) as `cli.rs` reads it.

pub mod command;
pub mod deeplink;
pub mod version;

pub use command::{execute, host};

use crate::platform::info_plist;

const SUBCOMMANDS: [&str; 2] = ["run", "login"];

/// What the process was started to do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Invocation {
    Window,
    Version,
    InfoPlist,
    Command(Vec<String>),
}

#[must_use]
pub fn invocation(args: Vec<String>) -> Invocation {
    let Some(first) = args.first() else {
        return Invocation::Window;
    };
    if version::requested(&args) {
        Invocation::Version
    } else if info_plist::requested(&args) {
        Invocation::InfoPlist
    } else if SUBCOMMANDS.contains(&first.as_str()) {
        Invocation::Command(args)
    } else {
        Invocation::Window
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(list: &[&str]) -> Vec<String> {
        list.iter().map(|arg| (*arg).to_owned()).collect()
    }

    #[test]
    fn no_arguments_open_the_window() {
        assert_eq!(invocation(Vec::new()), Invocation::Window);
    }

    #[test]
    fn a_directory_a_link_or_a_flag_opens_the_window() {
        for list in [
            &["/work/project"][..],
            &["sp-harness://open?x=1"],
            &["--run"],
            &["/work", "run"],
            &["--brand", "graphite", "--version"],
            &["--state", "hello", "-V"],
            &["--snap", "a.png", "--info-plist"],
        ] {
            assert_eq!(invocation(args(list)), Invocation::Window, "{list:?}");
        }
    }

    #[test]
    fn run_and_login_are_subcommands_with_their_arguments() {
        let run = args(&["run", "--workspace", "/w", "--prompt", "hi"]);
        assert_eq!(invocation(run.clone()), Invocation::Command(run));
        let login = args(&["login", "--stdin", "--instance", "http://127.0.0.1:1"]);
        assert_eq!(invocation(login.clone()), Invocation::Command(login));
        assert_eq!(invocation(args(&["Run"])), Invocation::Window);
    }

    #[test]
    fn the_version_and_the_plist_are_asked_for_in_first_place() {
        assert_eq!(invocation(args(&["--version"])), Invocation::Version);
        assert_eq!(
            invocation(args(&["-V", "--brand", "graphite"])),
            Invocation::Version
        );
        assert_eq!(invocation(args(&["--info-plist"])), Invocation::InfoPlist);
        assert_eq!(
            invocation(args(&["run", "--version"])),
            Invocation::Command(args(&["run", "--version"]))
        );
    }
}
