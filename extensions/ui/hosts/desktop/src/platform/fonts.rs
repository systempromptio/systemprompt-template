//! N6: the UI is drawn in a family the theme declares, never one the system
//! picked for it. The theme hands Rune its font files and its family list
//! (`AppSpec::fonts`, `AppSpec::families`): the platform's interface face
//! first (decision 18: Segoe UI Variable on Windows), then the brand's
//! embedded one. A list that matches nothing installed or embedded makes Rune
//! shape in whatever the system offers, silently. So on the first frame that
//! draws text the host reads the family Rune actually shaped each text run
//! with and says loudly when most runs are in none of the declared ones.

use std::collections::BTreeMap;

use systemprompt_ui_views::components::theme::UiTheme;
use systemprompt_ui_views::components::theme::rune::{App, Runtime};

fn families(list: &str) -> Vec<String> {
    list.split(',')
        .map(|name| {
            name.trim()
                .trim_matches(|c| c == '"' || c == '\'')
                .to_owned()
        })
        .filter(|name| !name.is_empty())
        .collect()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Verdict {
    Declared(String),
    Fallback {
        expected: Vec<String>,
        drawn: BTreeMap<String, usize>,
    },
}

// Why: The family most text runs were drawn in must be a declared one; mono
// runs (code, paths) use the system's monospaced family and are the minority.
pub(super) fn verdict(expected: &[String], drawn: &[String]) -> Verdict {
    let mut tally: BTreeMap<String, usize> = BTreeMap::new();
    for family in drawn {
        *tally.entry(family.clone()).or_default() += 1;
    }
    let most = tally
        .iter()
        .max_by_key(|(_, count)| **count)
        .map(|(family, _)| family.clone());
    match most {
        Some(family) if expected.iter().any(|e| e.eq_ignore_ascii_case(&family)) => {
            Verdict::Declared(family)
        },
        _ => Verdict::Fallback {
            expected: expected.to_vec(),
            drawn: tally,
        },
    }
}

// Why: Registers the check on `app`. It takes `App::on_frame_drawn`, which
// holds one hook: a caller that needs that hook too must call it from there.
pub(super) fn check_on_first_frame<S: 'static>(app: App<S>, theme: &'static UiTheme) -> App<S> {
    let expected = families(theme.families().0);
    let mut done = false;
    app.on_frame_drawn(move |runtime: &Runtime<S>| {
        if done {
            return;
        }
        let drawn: Vec<String> = runtime
            .elements()
            .into_iter()
            .filter_map(|element| element.text_style?.family)
            .collect();
        if drawn.is_empty() {
            return;
        }
        done = true;
        match verdict(&expected, &drawn) {
            Verdict::Declared(family) => tracing::info!(%family, "the UI is drawn in a family the theme declares"),
            Verdict::Fallback { expected, drawn } => {
                let line = format!(
                    "N6 FAILED: the UI is drawn in none of the theme's families {expected:?}; text runs were drawn in {drawn:?}. \
                     The theme's family list matches no installed face and none of its embedded font files."
                );
                tracing::error!("{line}");
                eprintln!("harness: {line}");
            },
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn runs(families: &[&str]) -> Vec<String> {
        families.iter().map(|f| (*f).to_owned()).collect()
    }

    #[test]
    fn the_families_of_a_css_list_are_unquoted_in_order() {
        assert_eq!(
            families("\"Segoe UI Variable Text\", 'Segoe UI', Open Sans"),
            runs(&["Segoe UI Variable Text", "Segoe UI", "Open Sans"])
        );
        assert_eq!(families("Inter"), runs(&["Inter"]));
    }

    #[test]
    fn any_declared_family_drawing_most_runs_passes() {
        let declared = runs(&["Segoe UI Variable Text", "Segoe UI", "Open Sans"]);
        let drawn = runs(&["Segoe UI", "segoe ui", "Consolas"]);
        assert!(matches!(verdict(&declared, &drawn), Verdict::Declared(_)));
        let brand = runs(&["Open Sans", "Open Sans", "Segoe UI"]);
        assert_eq!(
            verdict(&declared, &brand),
            Verdict::Declared("Open Sans".to_owned())
        );
    }

    #[test]
    fn a_system_fallback_fails_loudly() {
        let declared = runs(&["Inter"]);
        let drawn = runs(&["DejaVu Sans", "DejaVu Sans", "Inter"]);
        assert!(matches!(
            verdict(&declared, &drawn),
            Verdict::Fallback { .. }
        ));
        assert!(matches!(
            verdict(&declared, &runs(&["Noto Sans"])),
            Verdict::Fallback { .. }
        ));
    }
}
