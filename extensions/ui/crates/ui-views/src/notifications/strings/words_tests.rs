//! Tests that every language table covers the inbox words and their counted
//! forms.

use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_components::locale::parity::assert_parity;

use super::{NoticeWords, summary_title, unread};
use systemprompt_ui_sections::notifications::{Actor, ArrivalSummary, NoticeKind};

#[test]
fn every_language_answers_every_key_with_the_same_placeholders() {
    assert_parity::<NoticeWords>();
}

#[test]
fn the_unread_count_takes_each_language_plural() {
    assert_eq!(unread(Locale::En, 3, false), "3 unread");
    assert_eq!(unread(Locale::En, 9, true), "9+ unread");
    assert_eq!(unread(Locale::Fr, 1, false), "1 non lue");
    assert_eq!(unread(Locale::Fr, 2, false), "2 non lues");
    assert_eq!(unread(Locale::Es, 0, false), "Todo leído");
}

#[test]
fn a_summary_names_one_actor_and_kind_or_only_the_count() {
    let victor = Actor {
        key: "victor-peris".to_owned(),
        name: "Victor Peris".to_owned(),
        agent: false,
    };
    let one = ArrivalSummary {
        count: 96,
        actor: Some(victor),
        kind: Some(NoticeKind::Shared),
        source: None,
    };
    assert_eq!(
        summary_title(Locale::En, &one),
        "Victor Peris shared 96 files"
    );
    let mixed = ArrivalSummary {
        count: 5,
        actor: None,
        kind: None,
        source: None,
    };
    assert_eq!(summary_title(Locale::En, &mixed), "5 new notifications");
}
