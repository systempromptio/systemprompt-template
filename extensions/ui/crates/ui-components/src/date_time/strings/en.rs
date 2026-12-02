//! The words in English.

use super::DateWords;

#[must_use]
pub(super) const fn text(key: DateWords) -> &'static str {
    match key {
        DateWords::Year => "Year",
        DateWords::Month => "Month",
        DateWords::Day => "Day",
        DateWords::Hour => "Hour",
        DateWords::Minute => "Minute",
        DateWords::Zone => "Time zone",
        DateWords::Said => "{{date}} at {{time}}, {{zone}}",
        DateWords::Skipped => {
            "{{time}} does not exist in {{zone}} because the clocks change; it becomes {{shifted}}"
        },
        DateWords::BeforeMin => "Choose a time on or after {{min}}",
        DateWords::AfterMax => "Choose a time on or before {{max}}",
        DateWords::UnknownZone => "The time zone «{{zone}}» is not known",
    }
}
