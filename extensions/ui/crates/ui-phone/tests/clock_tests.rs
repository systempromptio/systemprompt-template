// Time in words: relative in lists, absolute on detail and in labels, and a
// schedule's cadence.

use chrono::TimeDelta;
use systemprompt_ui_phone::clock::{absolute, cadence, relative, same_minute};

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

#[test]
fn a_cadence_reads_in_words_with_or_without_seconds() {
    assert_eq!(cadence("0 0 9 * * *"), "Every day at 09:00 UTC");
    assert_eq!(cadence("30 8 * * 1-5"), "Weekdays at 08:30 UTC");
    assert_eq!(cadence("0 0 9 * * 1"), "Every Monday at 09:00 UTC");
    assert_eq!(cadence("0 0 * * * *"), "Every hour");
    assert_eq!(cadence("0 */15 * * * *"), "Every 15 minutes");
    assert_eq!(cadence("0 0 */6 * * *"), "Every 6 hours");
    assert_eq!(cadence("0 0 7 1 * *"), "Monthly on day 1 at 07:00 UTC");
    assert_eq!(cadence("0 0 9 * 6 *"), "On the schedule 0 0 9 * 6 *");
    assert_eq!(cadence("nonsense"), "On the schedule nonsense");
}
