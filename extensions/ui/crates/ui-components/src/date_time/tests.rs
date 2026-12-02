//! The routine form's date-time: parsing, segment steps, typed values,
//! bounds, and the hours a DST change skips or repeats, through chrono-tz.

use chrono::{NaiveDateTime, TimeZone, Utc};

use super::{
    DateProblem, DateSegment, Placed, check, clamp, format, parse, place, set, step, zone,
};

fn wall(text: &str) -> NaiveDateTime {
    parse(text).expect("a wall time")
}

#[test]
fn both_written_forms_parse_and_junk_does_not() {
    assert_eq!(wall("2026-03-29T02:30"), wall("2026-03-29 02:30"));
    assert_eq!(format(wall(" 2026-12-02 09:05 ")), "2026-12-02 09:05");
    assert!(parse("2026-02-30 10:00").is_none());
    assert!(parse("tomorrow").is_none());
}

#[test]
fn a_month_step_takes_the_last_day_when_the_day_is_past_it() {
    let jan = wall("2026-01-31 10:00");
    assert_eq!(step(jan, DateSegment::Month, 1), wall("2026-02-28 10:00"));
    assert_eq!(step(jan, DateSegment::Year, -1), wall("2025-01-31 10:00"));
    assert_eq!(step(jan, DateSegment::Minute, -1), wall("2026-01-31 09:59"));
    assert_eq!(step(jan, DateSegment::Day, 1), wall("2026-02-01 10:00"));
}

#[test]
fn a_typed_value_out_of_range_is_refused() {
    let at = wall("2024-02-29 10:00");
    assert_eq!(
        set(at, DateSegment::Year, 2025),
        Some(wall("2025-02-28 10:00"))
    );
    assert_eq!(set(at, DateSegment::Month, 13), None);
    assert_eq!(set(at, DateSegment::Hour, 24), None);
    assert_eq!(
        set(at, DateSegment::Day, 31),
        Some(wall("2024-02-29 10:00"))
    );
    assert_eq!(set(at, DateSegment::Day, 0), None);
}

#[test]
fn the_spring_gap_moves_to_the_first_real_minute() {
    let tz = zone("Europe/Brussels").expect("known");
    let Placed::Skipped(at) = place(wall("2026-03-29 02:30"), tz) else {
        panic!("02:30 is skipped in Brussels");
    };
    assert_eq!(at.naive_local(), wall("2026-03-29 03:00"));
    let problem = check(wall("2026-03-29 02:30"), "Europe/Brussels", None, None);
    assert_eq!(problem, Err(DateProblem::Skipped(at)));
}

#[test]
fn the_autumn_repeat_takes_the_earlier_hour() {
    let tz = zone("Europe/Brussels").expect("known");
    let Placed::Repeated(at) = place(wall("2026-10-25 02:30"), tz) else {
        panic!("02:30 happens twice in Brussels");
    };
    assert_eq!(
        at.with_timezone(&Utc),
        Utc.with_ymd_and_hms(2026, 10, 25, 0, 30, 0).unwrap()
    );
}

#[test]
fn the_bounds_clamp_by_instant_in_any_zone() {
    let tz = zone("America/New_York").expect("known");
    let min = Utc.with_ymd_and_hms(2026, 6, 1, 12, 0, 0).unwrap();
    let max = Utc.with_ymd_and_hms(2026, 6, 30, 12, 0, 0).unwrap();
    let early = wall("2026-05-01 08:00");
    assert_eq!(
        clamp(early, tz, Some(min), Some(max)),
        wall("2026-06-01 08:00")
    );
    assert_eq!(
        clamp(wall("2027-01-01 00:00"), tz, None, Some(max)),
        wall("2026-06-30 08:00")
    );
    assert_eq!(
        clamp(wall("2026-06-15 08:00"), tz, Some(min), Some(max)),
        wall("2026-06-15 08:00")
    );
    assert_eq!(
        check(early, "America/New_York", Some(min), None),
        Err(DateProblem::BeforeMin(min))
    );
}

#[test]
fn an_unknown_zone_is_a_problem() {
    assert_eq!(
        check(wall("2026-06-01 08:00"), "Mars/Olympus", None, None),
        Err(DateProblem::UnknownZone)
    );
}
