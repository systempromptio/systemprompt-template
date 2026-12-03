//! The phone's Scheduled words in English.

use super::ScheduledPhoneWords;

#[must_use]
pub(super) const fn text(key: ScheduledPhoneWords) -> &'static str {
    match key {
        ScheduledPhoneWords::Schedules => "Schedules",
        ScheduledPhoneWords::Schedule => "Schedule",
        ScheduledPhoneWords::NewSchedule => "New schedule",
        ScheduledPhoneWords::EditSchedule => "Edit schedule",
        ScheduledPhoneWords::Credentials => "Credentials",
        ScheduledPhoneWords::You => "You",
        ScheduledPhoneWords::Started => "{{name}} started a run",
    }
}
