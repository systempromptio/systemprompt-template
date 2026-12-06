// When an instance last synced: just now under a minute, whole minutes
// under an hour, whole hours under a day, the host's clock time past it,
// and the sentence in every language.

use systemprompt_ui_views::accounts::{Synced, synced_line};
use systemprompt_ui_views::components::locale::Locale;

fn at(seconds: i64) -> Synced {
    Synced::since(seconds, || "4 Dec 09:30".to_owned())
}

#[test]
fn the_age_falls_in_its_bucket() {
    assert_eq!(at(0), Synced::JustNow);
    assert_eq!(at(59), Synced::JustNow);
    assert_eq!(at(60), Synced::Minutes(1));
    assert_eq!(at(3_599), Synced::Minutes(59));
    assert_eq!(at(3_600), Synced::Hours(1));
    assert_eq!(at(86_399), Synced::Hours(23));
}

#[test]
fn past_a_day_it_reads_the_clock_and_a_future_stamp_is_just_now() {
    assert_eq!(at(86_400), Synced::At("4 Dec 09:30".to_owned()));
    assert_eq!(at(-30), Synced::JustNow);
}

#[test]
fn the_clock_is_only_asked_for_past_a_day() {
    let asked = std::cell::Cell::new(false);
    let synced = Synced::since(120, || {
        asked.set(true);
        String::new()
    });
    assert_eq!(synced, Synced::Minutes(2));
    assert!(!asked.get());
}

#[test]
fn every_language_says_when() {
    assert_eq!(
        synced_line(Locale::En, &Synced::Minutes(3)),
        "Synced 3 min ago"
    );
    assert_eq!(synced_line(Locale::En, &Synced::JustNow), "Synced just now");
    assert_eq!(
        synced_line(Locale::En, &Synced::At("09:30".to_owned())),
        "Synced 09:30"
    );
    for l in [Locale::Es, Locale::Fr, Locale::Nl] {
        let said = synced_line(l, &Synced::Hours(2));
        assert!(said.contains('2') && !said.contains("{{"), "{said}");
    }
}
