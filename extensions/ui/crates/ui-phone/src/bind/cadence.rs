//! A schedule's cadence in words. The instance evaluates a schedule's cron
//! in UTC (`ScheduleCadence` in systemprompt-models), so every time named
//! here says UTC. The scheduler's dialect leads with a seconds field; a
//! five-field expression reads as one whose seconds are 0. A shape this
//! does not put in words is shown as the expression itself.

const DAYS: [&str; 7] = [
    "Sunday",
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
];

const NAMES: [&str; 7] = ["SUN", "MON", "TUE", "WED", "THU", "FRI", "SAT"];

fn number(field: &str, max: u32) -> Option<u32> {
    field.parse::<u32>().ok().filter(|n| *n <= max)
}

fn step(field: &str, max: u32) -> Option<u32> {
    field
        .strip_prefix("*/")
        .and_then(|n| number(n, max))
        .filter(|n| *n > 0)
}

// Why: Sunday is 0 and 7 in cron, and a day may be written by its name.
fn day(field: &str) -> Option<usize> {
    let upper = field.to_ascii_uppercase();
    NAMES
        .iter()
        .position(|name| *name == upper)
        .or_else(|| number(field, 7).and_then(|n| usize::try_from(n % 7).ok()))
}

fn ordinal(n: u32) -> String {
    let suffix = match (n % 10, n % 100) {
        (_, 11..=13) => "th",
        (1, _) => "st",
        (2, _) => "nd",
        (3, _) => "rd",
        _ => "th",
    };
    format!("{n}{suffix}")
}

fn days_words(field: &str) -> Option<String> {
    let upper = field.to_ascii_uppercase();
    match upper.as_str() {
        "*" => return Some("Every day".to_owned()),
        "1-5" | "MON-FRI" => return Some("Weekdays".to_owned()),
        "0,6" | "6,0" | "6,7" | "SAT,SUN" | "SUN,SAT" => return Some("Weekends".to_owned()),
        _ => {},
    }
    day(field)
        .and_then(|d| DAYS.get(d))
        .map(|name| format!("Every {name}"))
}

fn words(minute: &str, hour: &str, dom: &str, month: &str, dow: &str) -> Option<String> {
    if month != "*" {
        return None;
    }
    let every_day = dom == "*" && dow == "*";
    match (minute, hour) {
        ("*", "*") if every_day => return Some("Every minute".to_owned()),
        (m, "*") if every_day => {
            if let Some(n) = step(m, 59) {
                return Some(if n == 1 {
                    "Every minute".to_owned()
                } else {
                    format!("Every {n} minutes")
                });
            }
            return match number(m, 59)? {
                0 => Some("Every hour".to_owned()),
                at => Some(format!("Every hour at {at} minutes past")),
            };
        },
        ("0", h) if every_day && h.starts_with("*/") => {
            let n = step(h, 23)?;
            return Some(if n == 1 {
                "Every hour".to_owned()
            } else {
                format!("Every {n} hours")
            });
        },
        _ => {},
    }
    let at = format!("{:02}:{:02} UTC", number(hour, 23)?, number(minute, 59)?);
    match (dom, dow) {
        ("*", dow) => Some(format!("{} at {at}", days_words(dow)?)),
        (dom, "*") => Some(format!(
            "On the {} of every month at {at}",
            ordinal(number(dom, 31).filter(|n| *n > 0)?)
        )),
        _ => None,
    }
}

// Why: the cadence a schedule row shows; the expression itself when its
// shape has no words here.
#[must_use]
#[expect(
    clippy::match_same_arms,
    reason = "the arms name distinct cases that agree today"
)]
pub fn cadence_words(cron: &str) -> String {
    let fields: Vec<&str> = cron.split_whitespace().collect();
    let read = match fields.as_slice() {
        [minute, hour, dom, month, dow] => words(minute, hour, dom, month, dow),
        ["0", minute, hour, dom, month, dow] => words(minute, hour, dom, month, dow),
        _ => None,
    };
    read.unwrap_or_else(|| cron.trim().to_owned())
}
