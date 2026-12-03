//! The phone's Scheduled words in French.

use super::ScheduledPhoneWords;

#[must_use]
pub(super) const fn text(key: ScheduledPhoneWords) -> &'static str {
    match key {
        ScheduledPhoneWords::Schedules => "Planifications",
        ScheduledPhoneWords::Schedule => "Planification",
        ScheduledPhoneWords::NewSchedule => "Nouvelle planification",
        ScheduledPhoneWords::EditSchedule => "Modifier la planification",
        ScheduledPhoneWords::Credentials => "Identifiants",
        ScheduledPhoneWords::You => "Vous",
        ScheduledPhoneWords::Started => "{{name}} a lancé une exécution",
    }
}
