//! Every word the schedule page shows, one table per language, so the view
//! body holds none.

use systemprompt_ui_components::locale::{Catalogue, Locale};

mod en;
mod es;
mod fr;
mod nl;

systemprompt_ui_components::catalogue_keys! {
    /// A word or sentence the schedule page draws.
    pub(crate) enum ScheduleWords {
        Title,
        PageLabel,
        Status,
        Active,
        Agent,
        Cadence,
        NextRun,
        NoNextRun,
        LastRun,
        NeverRan,
        Pause,
        Resume,
        RunNow,
        Runs,
        AllRuns,
        ScheduleRuns,
        RunsNotOffered,
        Questions,
        QuestionsHint,
        Answer,
        AnswerNotOffered,
        Proposals,
        ProposalsHint,
        Review,
        ProposalNotOffered,
        Manage,
        Edit,
        Delete,
        ManageNotOffered,
        Gone,
        GoneNext,
    }
}

impl Catalogue for ScheduleWords {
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
    use super::ScheduleWords;
    use systemprompt_ui_components::locale::parity::assert_parity;

    #[test]
    fn every_language_answers_every_key_with_the_same_placeholders() {
        assert_parity::<ScheduleWords>();
    }
}
