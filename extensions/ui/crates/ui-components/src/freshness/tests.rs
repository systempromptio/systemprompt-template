//! The badge's line in each state and locale, and when it can refresh.

use super::{Fresh, FreshnessBadge};
use crate::locale::Locale;

fn line(state: Fresh, at: Option<&str>, locale: Locale) -> String {
    let badge = FreshnessBadge::new("b", state);
    match at {
        Some(at) => badge.at(at).line(locale),
        None => badge.line(locale),
    }
}

#[test]
fn a_fresh_badge_says_when_the_data_is_from() {
    assert_eq!(
        line(Fresh::Current, Some("09:26"), Locale::En),
        "Data from 09:26"
    );
    assert_eq!(
        line(Fresh::Current, Some("09:26"), Locale::Es),
        "Datos de 09:26"
    );
    assert_eq!(
        line(Fresh::Current, Some("09:26"), Locale::Fr),
        "Données de 09:26"
    );
    assert_eq!(
        line(Fresh::Current, Some("09:26"), Locale::Nl),
        "Gegevens van 09:26"
    );
}

#[test]
fn every_state_has_its_own_line_in_every_locale() {
    for locale in Locale::ALL {
        let mut seen = Vec::new();
        for state in [
            Fresh::Never,
            Fresh::Current,
            Fresh::Stale,
            Fresh::Refreshing,
            Fresh::Failed,
            Fresh::Withheld,
        ] {
            let said = line(state, Some("09:26"), locale);
            assert!(!said.contains("{{"), "{state:?} {locale:?}");
            assert!(!seen.contains(&said), "{state:?} {locale:?} repeats a line");
            seen.push(said);
        }
    }
}

#[test]
fn the_time_rides_with_the_state_when_there_is_one() {
    assert_eq!(
        line(Fresh::Stale, Some("09:26"), Locale::En),
        "Data from 09:26, out of date"
    );
    assert_eq!(
        line(Fresh::Refreshing, Some("09:26"), Locale::En),
        "Refreshing, data from 09:26"
    );
    assert_eq!(
        line(Fresh::Failed, Some("09:26"), Locale::En),
        "Refresh failed, data from 09:26"
    );
}

#[test]
fn a_state_with_no_time_says_the_state_alone() {
    assert_eq!(line(Fresh::Stale, None, Locale::En), "Out of date");
    assert_eq!(line(Fresh::Refreshing, Some(" "), Locale::En), "Refreshing");
    assert_eq!(line(Fresh::Failed, None, Locale::Nl), "Verversen mislukt");
    assert_eq!(line(Fresh::Current, None, Locale::En), "Not loaded yet");
}

#[test]
fn only_a_running_or_withheld_badge_cannot_refresh() {
    for (state, can) in [
        (Fresh::Never, true),
        (Fresh::Current, true),
        (Fresh::Stale, true),
        (Fresh::Failed, true),
        (Fresh::Refreshing, false),
        (Fresh::Withheld, false),
    ] {
        assert_eq!(
            FreshnessBadge::new("b", state).can_refresh(),
            can,
            "{state:?}"
        );
    }
}
