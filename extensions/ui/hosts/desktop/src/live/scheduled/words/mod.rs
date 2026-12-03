//! Every word the Scheduled destination's host side shows, one table per
//! language: the failures it names and the few labels it lends the views.

use systemprompt_ui_views::components::locale::{Catalogue, Locale};

mod en;
mod es;
mod fr;
mod nl;

systemprompt_ui_views::components::catalogue_keys! {
    /// A word or sentence the Scheduled host side draws.
    pub enum ScheduledHostWords {
        NotChanged,
        NotRun,
        CredentialNotChanged,
        Withheld,
        Detached,
        Store,
        Gone,
        Cloud,
        LocalRun,
        GrantKind,
        Reserved,
        OtherKind,
        Taken,
        Rejected,
        Invalid,
        CronCount,
        CronMinute,
        CronHour,
        CronDay,
        CronMonth,
        CronWeekday,
        CronNever,
        Zone,
        ThisComputer,
        Copy,
        ShowRuns,
        ShowPlans,
        PagesGroup,
        NotConnected,
    }
}

impl Catalogue for ScheduledHostWords {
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
    use super::ScheduledHostWords;
    use systemprompt_ui_views::components::locale::parity::assert_parity;

    #[test]
    fn every_language_answers_every_key_with_the_same_placeholders() {
        assert_parity::<ScheduledHostWords>();
    }
}
