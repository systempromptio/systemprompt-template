//! N6: the UI is drawn in the brand's embedded family, never a system
//! fallback. The theme hands Rune its font files and family names
//! (`AppSpec::fonts`, `AppSpec::families`); a family name that matches none
//! of those files makes Rune shape in whatever the system offers, silently.
//! So on the first frame that draws text the host reads the family Rune
//! actually shaped each text run with and says loudly when the brand's is not
//! the one drawn.

use std::collections::BTreeMap;

use systemprompt_ui_views::components::theme::UiTheme;
use systemprompt_ui_views::components::theme::rune::{App, Runtime};

/// The first family of a CSS family list, unquoted: the one the theme means.
fn first_family(list: &str) -> String {
    list.split(',')
        .next()
        .unwrap_or_default()
        .trim()
        .trim_matches(|c| c == '"' || c == '\'')
        .to_owned()
}

/// What one frame's text runs were drawn in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Verdict {
    Brand,
    Fallback { expected: String, drawn: BTreeMap<String, usize> },
}

/// The brand family must be the one most text runs were drawn in; mono runs
/// (code, paths) use the system's monospaced family and are the minority.
pub(super) fn verdict(expected: &str, drawn: &[String]) -> Verdict {
    let mut tally: BTreeMap<String, usize> = BTreeMap::new();
    for family in drawn {
        *tally.entry(family.clone()).or_default() += 1;
    }
    let brand = tally
        .iter()
        .filter(|(family, _)| family.eq_ignore_ascii_case(expected))
        .map(|(_, count)| *count)
        .sum::<usize>();
    let most = tally.values().copied().max().unwrap_or_default();
    if brand > 0 && brand == most {
        Verdict::Brand
    } else {
        Verdict::Fallback { expected: expected.to_owned(), drawn: tally }
    }
}

/// Registers the check on `app`. It takes `App::on_frame_drawn`, which
/// holds one hook: a caller that needs that hook too must call it from there.
pub(super) fn check_on_first_frame<S: 'static>(app: App<S>, theme: &'static UiTheme) -> App<S> {
    let expected = first_family(theme.families().0);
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
            Verdict::Brand => tracing::info!(family = %expected, "the UI is drawn in the embedded brand family"),
            Verdict::Fallback { expected, drawn } => {
                let line = format!(
                    "N6 FAILED: the UI is not drawn in the embedded family {expected:?}; text runs were drawn in {drawn:?}. \
                     The theme's family name matches none of its embedded font files."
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
    fn the_first_family_of_a_css_list_is_unquoted() {
        assert_eq!(first_family("\"Plus Jakarta Sans\", sans-serif"), "Plus Jakarta Sans");
        assert_eq!(first_family("Inter"), "Inter");
    }

    #[test]
    fn the_brand_family_drawing_most_runs_passes() {
        let drawn = runs(&["Inter", "Inter", "DejaVu Sans Mono"]);
        assert_eq!(verdict("Inter", &drawn), Verdict::Brand);
    }

    #[test]
    fn a_system_fallback_fails_loudly() {
        let drawn = runs(&["DejaVu Sans", "DejaVu Sans", "Inter"]);
        assert!(matches!(verdict("Inter", &drawn), Verdict::Fallback { .. }));
        assert!(matches!(verdict("Inter", &runs(&["Noto Sans"])), Verdict::Fallback { .. }));
    }
}
