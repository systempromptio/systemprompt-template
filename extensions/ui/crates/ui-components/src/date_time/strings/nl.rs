//! The words in Dutch.

use super::DateWords;

#[must_use]
pub(super) const fn text(key: DateWords) -> &'static str {
    match key {
        DateWords::Year => "Jaar",
        DateWords::Month => "Maand",
        DateWords::Day => "Dag",
        DateWords::Hour => "Uur",
        DateWords::Minute => "Minuut",
        DateWords::Zone => "Tijdzone",
        DateWords::Said => "{{date}} om {{time}}, {{zone}}",
        DateWords::Skipped => {
            "{{time}} bestaat niet in {{zone}} door de klokwissel; het wordt {{shifted}}"
        },
        DateWords::BeforeMin => "Kies een tijd op of na {{min}}",
        DateWords::AfterMax => "Kies een tijd op of voor {{max}}",
        DateWords::UnknownZone => "De tijdzone «{{zone}}» is onbekend",
    }
}
