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
        ThisComputer,
        ShowRuns,
        ShowPlans,
        PagesGroup,
        NotConnected,
        CloudUnavailable,
        NoEvents,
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
    use systemprompt_ui_views::components::locale::{Catalogue, Locale};

    #[test]
    fn every_language_answers_every_key_with_the_same_placeholders() {
        assert_parity::<ScheduledHostWords>();
    }

    #[test]
    fn the_agent_sentences_are_written_in_every_language() {
        for locale in [Locale::En, Locale::Es, Locale::Fr, Locale::Nl] {
            assert!(!ScheduledHostWords::CloudUnavailable.text(locale).is_empty());
            assert!(!ScheduledHostWords::NoEvents.text(locale).is_empty());
        }
    }
}
