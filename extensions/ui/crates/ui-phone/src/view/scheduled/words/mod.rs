//! The words the phone itself adds to Scheduled, one table per language:
//! its pages' titles in the bar, whose a schedule is, and a run it started.

use systemprompt_ui_components::locale::{Catalogue, Locale};

mod en;
mod es;
mod fr;
mod nl;

systemprompt_ui_components::catalogue_keys! {
    pub(crate) enum ScheduledPhoneWords {
        Schedules,
        Schedule,
        NewSchedule,
        EditSchedule,
        Credentials,
        You,
        Started,
    }
}

impl Catalogue for ScheduledPhoneWords {
    fn text(self, locale: Locale) -> &'static str {
        match locale {
            Locale::En => en::text(self),
            Locale::Es => es::text(self),
            Locale::Fr => fr::text(self),
            Locale::Nl => nl::text(self),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::ScheduledPhoneWords;
    use systemprompt_ui_components::locale::parity::assert_parity;

    #[test]
    fn every_language_answers_every_key_with_the_same_placeholders() {
        assert_parity::<ScheduledPhoneWords>();
    }
}
