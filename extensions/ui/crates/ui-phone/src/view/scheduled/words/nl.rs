//! The phone's Scheduled words in Dutch.

use super::ScheduledPhoneWords;

#[must_use]
pub(super) const fn text(key: ScheduledPhoneWords) -> &'static str {
    match key {
        ScheduledPhoneWords::Schedules => "Planningen",
        ScheduledPhoneWords::Schedule => "Planning",
        ScheduledPhoneWords::NewSchedule => "Nieuwe planning",
        ScheduledPhoneWords::EditSchedule => "Planning bewerken",
        ScheduledPhoneWords::Credentials => "Referenties",
        ScheduledPhoneWords::You => "Jij",
        ScheduledPhoneWords::Started => "{{name}} heeft een uitvoering gestart",
    }
}
