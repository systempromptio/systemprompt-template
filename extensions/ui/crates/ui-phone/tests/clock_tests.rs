// Time in words: relative in lists, absolute on detail and in labels.

use chrono::TimeDelta;
use systemprompt_ui_phone::clock::{absolute, relative, same_minute};

use crate::support::now;

#[test]
fn relative_time_reads_in_words_at_its_edges() {
    let at = |seconds: i64| now() - TimeDelta::seconds(seconds);
    assert_eq!(relative(now(), at(10)), "just now");
    assert_eq!(relative(now(), at(-10)), "in a moment");
    assert_eq!(relative(now(), at(60)), "1 min ago");
    assert_eq!(relative(now(), at(59 * 60)), "59 min ago");
    assert_eq!(relative(now(), at(3 * 3600)), "3 h ago");
    assert_eq!(relative(now(), at(-2 * 3600)), "in 2 h");
    assert_eq!(relative(now(), at(2 * 86_400)), "2 d ago");
    assert_eq!(relative(now(), at(10 * 86_400)), "20 Nov");
}

#[test]
fn absolute_time_names_the_day_and_the_zone() {
    assert_eq!(absolute(now()), "30 Nov 2026, 09:00 UTC");
    assert!(same_minute(now(), now() + TimeDelta::seconds(59)));
    assert!(!same_minute(now(), now() + TimeDelta::seconds(60)));
}
