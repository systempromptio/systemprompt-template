//! The version request:
//!
//! `harness --version` or `harness -V`, in first place only, prints the build's
//! display name and version (the old shell's line) followed by the embedded
//! theme and its digest (gate G9), and exits before any window opens or a
//! subcommand runs.

use systemprompt_harness_brand::Identity;
use systemprompt_ui_views::components::theme::UiTheme;

pub const FLAGS: [&str; 2] = ["--version", "-V"];

#[must_use]
pub fn requested(args: &[String]) -> bool {
    args.first()
        .is_some_and(|first| FLAGS.contains(&first.as_str()))
}

#[must_use]
pub fn line(identity: &Identity, theme: &UiTheme) -> String {
    format!(
        "{} {} theme {} {}",
        identity.display_name(),
        identity.version(),
        theme.id(),
        theme.digest()
    )
}

#[cfg(test)]
mod tests {
    use systemprompt_ui_views::components::theme::Embedded;

    use super::*;

    #[test]
    fn the_line_names_the_build_then_the_theme_digest() {
        let identity = systemprompt_harness_brand::identity();
        for brand in Embedded::ALL {
            let theme = UiTheme::embedded(brand);
            let text = line(identity, theme);
            assert!(
                text.starts_with(&format!(
                    "{} {} ",
                    identity.display_name(),
                    identity.version()
                )),
                "{text}"
            );
            assert!(
                text.ends_with(&format!("theme {} {}", brand.id(), theme.digest())),
                "{text}"
            );
        }
    }

    #[test]
    fn only_the_first_argument_asks_for_the_version() {
        let ask =
            |list: &[&str]| requested(&list.iter().map(|a| (*a).to_owned()).collect::<Vec<_>>());
        assert!(ask(&["--version"]));
        assert!(ask(&["-V"]));
        assert!(!ask(&[]));
        assert!(!ask(&["run", "--version"]));
        assert!(!ask(&["-v"]));
    }
}
