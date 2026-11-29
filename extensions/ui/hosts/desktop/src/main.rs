//! Desktop host: one window showing the hello view in a brand's theme.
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
//!   --scene <name>        start from a named state (scripts/ui/tour.sh)
//! The host's own:
//!   --brand systemprompt|graphite   the embedded theme (default systemprompt)
//!   --version                       the version and the theme digest (gate G9)
//! There is no reduced-motion flag at this rev. With no flags it opens a
//! window.

use systemprompt_ui_views::components::theme::rune::{App, AppSpec};
use systemprompt_ui_views::components::theme::{Embedded, UiTheme, install};
use systemprompt_ui_views::hello::{self, SIZE, State, TITLE};

#[derive(Debug, PartialEq, Eq)]
struct Cli {
    brand: Embedded,
    version: bool,
    rune: Vec<String>,
}

fn brand(name: &str) -> Result<Embedded, String> {
    Embedded::from_id(name).ok_or_else(|| {
        let known: Vec<&str> = Embedded::ALL.iter().map(|b| b.id()).collect();
        format!("--brand {name:?}: expected one of {}", known.join(", "))
    })
}

fn parse(args: impl IntoIterator<Item = String>) -> Result<Cli, String> {
    let mut cli = Cli {
        brand: Embedded::Systemprompt,
        version: false,
        rune: Vec::new(),
    };
    let mut args = args.into_iter();
    while let Some(arg) = args.next() {
        if arg == "--version" {
            cli.version = true;
        } else if arg == "--brand" {
            let name = args.next().ok_or("--brand needs a value")?;
            cli.brand = brand(&name)?;
        } else if let Some(name) = arg.strip_prefix("--brand=") {
            cli.brand = brand(name)?;
        } else {
            cli.rune.push(arg);
        }
    }
    Ok(cli)
}

fn version_line(theme: &UiTheme) -> String {
    format!(
        "{} {} theme {} {}",
        env!("CARGO_PKG_NAME"),
        env!("CARGO_PKG_VERSION"),
        theme.id(),
        theme.digest()
    )
}

fn main() {
    let cli = parse(std::env::args().skip(1)).unwrap_or_else(|error| {
        eprintln!("{error}");
        std::process::exit(2)
    });
    let theme = UiTheme::embedded(cli.brand);
    if cli.version {
        println!("{}", version_line(theme));
        return;
    }
    install(theme);
    App::new(AppSpec::<State> {
        scenes: hello::SCENES,
        fonts: theme.fonts(),
        families: theme.families(),
        ..AppSpec::new(TITLE, SIZE, State::default, hello::view)
    })
    .args(cli.rune)
    .run();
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
    fn version_names_the_theme_digest() {
        for brand in Embedded::ALL {
            let theme = UiTheme::embedded(brand);
            let line = version_line(theme);
            assert!(
                line.ends_with(&format!("theme {} {}", brand.id(), theme.digest())),
                "{line}"
            );
        }
    }
}
