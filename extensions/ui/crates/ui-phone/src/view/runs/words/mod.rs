//! The words of the phone's Runs pages (the list, one run, the start form),
//! one table per language.

use systemprompt_ui_components::locale::{Catalogue, Locale};

mod en;
mod es;
mod fr;
mod nl;

systemprompt_ui_components::catalogue_keys! {
    pub(crate) enum PhoneRunsWords {
        Runs,
        Run,
        StartARun,
        ShowRuns,
        All,
        Active,
        Finished,
        RowLabel,
        RowWaiting,
        StartedTitle,
        StartedBody,
        OpenRun,
        NoRuns,
        RunsAppear,
        NoMatch,
        ChooseAll,
        WhatRuns,
        ShowOlder,
        EventLabel,
        Refused,
        HasFinished,
        Steer,
        SteerHint,
        Send,
        StopHeading,
        CancelAsk,
        CancelBody,
        CancelNext,
        CancelRun,
        Cancelling,
        HeaderLabel,
        ModeBy,
        WhatOutputs,
        NoOutputs,
        OutputsAppear,
        Outputs,
        WhatRun,
        NothingYet,
        EventsAppear,
        Log,
        AddressFault,
        ModeRemote,
        Unavailable,
        ModeUnavailable,
        Mode,
        StartRefused,
        StartRun,
        Agent,
        Prompt,
        PromptHint,
        Repository,
        RepositoryHint,
        BranchOrTag,
        WhatAgents,
        NoAgent,
        AgentsAppear,
    }
}

impl Catalogue for PhoneRunsWords {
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
    use super::PhoneRunsWords;
    use systemprompt_ui_components::locale::parity::assert_parity;

    #[test]
    fn every_language_answers_every_key_with_the_same_placeholders() {
        assert_parity::<PhoneRunsWords>();
    }
}
