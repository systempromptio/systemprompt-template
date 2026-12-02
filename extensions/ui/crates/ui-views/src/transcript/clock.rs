//! Times as a reader is told them: the absolute moment a relative time
//! ("6 min ago") stands for.

// Why: the civil-date arithmetic below yields a month from 1 to 12, so the
// last arm is December and not a fallback.
const fn month_name(month: i64) -> &'static str {
    match month {
        1 => "Jan",
        2 => "Feb",
        3 => "Mar",
        4 => "Apr",
        5 => "May",
        6 => "Jun",
        7 => "Jul",
        8 => "Aug",
        9 => "Sep",
        10 => "Oct",
        11 => "Nov",
        _ => "Dec",
    }
}

// Why: the absolute time a relative one stands for, in UTC, so a reader of
// "6 min ago" can ask for the exact moment.
#[must_use]
pub(crate) fn absolute(ms: i64) -> String {
    let days = ms.div_euclid(86_400_000);
    let minutes = ms.rem_euclid(86_400_000) / 60_000;
    // Why: days since 1970 to a civil date (the proleptic Gregorian
    // calendar), by eras of 400 years.
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    let name = month_name(month);
    format!(
        "{day} {name} {year}, {:02}:{:02} UTC",
        minutes / 60,
        minutes % 60
    )
}
