//! N6, type renders properly (decision 18): interface text is drawn in the
//! platform's interface face, the first family of the stack the theme
//! declares for this platform that resolves here, and only the wordmark
//! beside the brand mark is in the brand face. Rune reports the family it drew
//! with after fallback, not the one asked for, so a text passes when its
//! family is any family of that declared stack: in the pinned Linux image that
//! is the one of the Linux stack the image carries, not a name written here.
//! A face outside the stack is the fallback N6 refuses, the brand's embedded
//! face included, which Rune reaches only when none of the stack is
//! installed. The kit's mono face is Rune's platform monospaced slot by the
//! theme's design, so a family named as monospaced passes too.

use crate::error::RuleViolation;
use systemprompt_ui_components::theme::{Embedded, INTERFACE_FAMILIES, UiTheme, current};

use crate::capture::Capture;
use crate::drawn::{Drawn, name};

// Why: the key the compact drawer's head gives the product name beside the
// brand mark (ui-views frame/sidebar/head.rs), the one text drawn in the
// brand face; the desktop header row draws the mark alone.
const WORDMARK_KEY: &str = "product-name";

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

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct Allowed {
    pub(super) interface: Vec<String>,
    pub(super) wordmark: Vec<String>,
}

fn clean(mut names: Vec<String>) -> Vec<String> {
    names.retain(|n| !n.is_empty() && !n.ends_with("fallback") && !GENERIC.contains(&n.as_str()));
    names.sort();
    names.dedup();
    names
}

pub(super) fn allowed() -> Allowed {
    let interface: Vec<String> = INTERFACE_FAMILIES.iter().copied().map(squash).collect();
    let mut themes: Vec<&'static UiTheme> =
        Embedded::ALL.into_iter().map(UiTheme::embedded).collect();
    themes.push(current());
    let mut wordmark = interface.clone();
    for t in themes {
        wordmark.extend(t.brand_family().split(',').map(squash));
    }
    Allowed {
        interface: clean(interface),
        wordmark: clean(wordmark),
    }
}

// Why: Rune draws Apple's "System Font" from the San Francisco files, whose
// family reports under its own name (`.SF NS`, SF Pro).
fn system_font_alias(f: &str, stack: &[String]) -> bool {
    stack.iter().any(|s| s == "systemfont") && (f.starts_with(".sf") || f.starts_with("sfpro"))
}

pub(super) fn judge(family: &str, wordmark: bool, allowed: &Allowed) -> bool {
    let f = squash(family);
    let stack = if wordmark {
        &allowed.wordmark
    } else {
        &allowed.interface
    };
    stack.contains(&f) || system_font_alias(&f, stack) || f.ends_with("mono")
}

fn is_wordmark(d: &Drawn) -> bool {
    d.key.as_deref() == Some(WORDMARK_KEY)
}

pub(super) fn check(got: &Capture) -> Result<(), RuleViolation> {
    let allowed = allowed();
    let wrong = got.drawn.iter().find(|d| {
        d.text.as_deref().is_some_and(|t| !t.trim().is_empty())
            && d.family
                .as_deref()
                .is_some_and(|f| !judge(f, is_wordmark(d), &allowed))
    });
    match wrong {
        Some(d) if is_wordmark(d) => Err(RuleViolation::new(format!(
            "the wordmark {:?} is drawn in {:?}, not the brand face",
            name(d),
            d.family.as_deref().unwrap_or_default()
        ))),
        Some(d) => Err(RuleViolation::new(format!(
            "{:?} is drawn in {:?}, not the platform's interface face {INTERFACE_FAMILIES:?}",
            name(d),
            d.family.as_deref().unwrap_or_default()
        ))),
        None => Ok(()),
    }
}
