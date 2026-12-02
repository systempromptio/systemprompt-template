//! The words in French.

use super::DateWords;

#[must_use]
pub(super) const fn text(key: DateWords) -> &'static str {
    match key {
        DateWords::Year => "Année",
        DateWords::Month => "Mois",
        DateWords::Day => "Jour",
        DateWords::Hour => "Heure",
        DateWords::Minute => "Minute",
        DateWords::Zone => "Fuseau horaire",
        DateWords::Said => "{{date}} à {{time}}, {{zone}}",
        DateWords::Skipped => {
            "{{time}} n'existe pas en {{zone}} à cause du changement d'heure ; elle devient {{shifted}}"
        },
        DateWords::BeforeMin => "Choisissez une heure égale ou postérieure à {{min}}",
        DateWords::AfterMax => "Choisissez une heure égale ou antérieure à {{max}}",
        DateWords::UnknownZone => "Le fuseau horaire «{{zone}}» n'est pas connu",
    }
}
