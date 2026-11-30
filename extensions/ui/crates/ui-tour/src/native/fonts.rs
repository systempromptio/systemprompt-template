//! N6, type renders properly: every text is drawn in a family a brand
//! asked for by name, never in a system fallback. Rune reports the family
//! it drew with after fallback, not the one asked for, and a capture does not
//! know its cell's brand, so a text passes when its family is any family an
//! embedded brand names. The kit's mono face is Rune's platform monospaced
//! slot by the theme's design, so a family named as monospaced passes too.

use systemprompt_ui_components::theme::source::FontRole;
use systemprompt_ui_components::theme::{Embedded, UiTheme, current};

use crate::capture::Capture;
use crate::drawn::name;

// Why: names that select whatever the system has; a theme lists them as a
// last resort, and drawing with one is the fallback N6 refuses.
const GENERIC: &[&str] = &[
    "system-ui",
    "-apple-system",
    "blinkmacsystemfont",
    ".systemuifont",
    "sans-serif",
    "serif",
    "monospace",
    "ui-monospace",
    "ui-sans-serif",
];

fn squash(family: &str) -> String {
    family
        .chars()
        .filter(|c| !c.is_whitespace() && *c != '"' && *c != '\'')
        .flat_map(char::to_lowercase)
        .collect()
}

pub(super) fn allowed() -> Vec<String> {
    let mut themes: Vec<&'static UiTheme> =
        Embedded::ALL.into_iter().map(UiTheme::embedded).collect();
    themes.push(current());
    let mut names: Vec<String> = Vec::new();
    for t in themes {
        let (ui, _) = t.families();
        names.extend(ui.split(',').map(squash));
        for role in [FontRole::Ui, FontRole::Display, FontRole::Mono] {
            names.extend(
                t.resolved()
                    .ty
                    .families
                    .get(role)
                    .iter()
                    .map(String::as_str)
                    .map(squash),
            );
        }
    }
    names.retain(|n| !n.is_empty() && !n.ends_with("fallback") && !GENERIC.contains(&n.as_str()));
    names.sort();
    names.dedup();
    names
}

pub(super) fn judge(family: &str, allowed: &[String]) -> bool {
    let f = squash(family);
    allowed.contains(&f) || f.ends_with("mono")
}

pub(super) fn check(got: &Capture) -> Result<(), String> {
    let allowed = allowed();
    let wrong = got.drawn.iter().find(|d| {
        d.text.as_deref().is_some_and(|t| !t.trim().is_empty())
            && d.family.as_deref().is_some_and(|f| !judge(f, &allowed))
    });
    match wrong {
        Some(d) => Err(format!(
            "{:?} is drawn in {:?}, a system fallback, not an embedded brand face",
            name(d),
            d.family.as_deref().unwrap_or_default()
        )),
        None => Ok(()),
    }
}
