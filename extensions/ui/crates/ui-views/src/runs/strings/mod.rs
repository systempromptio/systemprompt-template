//! Every word the run pages show, one table per language, so the view
//! bodies hold none.

use systemprompt_screens::governance::Ago;
use systemprompt_ui_components::locale::{Catalogue, Locale};

use crate::governance::ago_in;

mod en;
mod es;
mod fr;
mod nl;

systemprompt_ui_components::catalogue_keys! {
    /// The words the run pages draw.
    pub(crate) enum RunWords {
        Retry,
        Agents,
        AgentsEmpty,
        AgentsFailed,
        AgentChosen,
        Outputs,
        OutputsEmpty,
        OutputsFailed,
        Start,
        StartAction,
        Starting,
        Agent,
        Mode,
        ModeRemote,
        ModeChecking,
        Prompt,
        Repository,
        RepositoryHint,
        GitRef,
        NoAgent,
        AddressFault,
        Started,
        OpenRun,
        CancelTitle,
        CancelBody,
        Keep,
        CancelRun,
        Cancelling,
        Schedules,
        SchedulesEmpty,
        SchedulesFailed,
        NewSchedule,
        Create,
        Creating,
        Close,
        Name,
        Cron,
        CronHint,
        Pause,
        Resume,
        RunNow,
        Active,
        Saved,
        Fired,
        Refused,
        Next,
        Last,
        CmdChooseAgent,
        CmdReloadAgents,
        CmdFirstAgent,
        CmdStart,
        CmdKeep,
        CmdReloadSchedules,
        CmdPause,
        CmdResume,
        CmdRunNow,
        CmdCloseForm,
        CmdCreate,
    }
}

impl Catalogue for RunWords {
    fn text(self, locale: Locale) -> &'static str {
        match locale {
            Locale::En => en::text(self),
            Locale::Es => es::text(self),
            Locale::Fr => fr::text(self),
            Locale::Nl => nl::text(self),
        }
    }
}

#[must_use]
pub(crate) fn word(locale: Locale, key: RunWords) -> &'static str {
    key.text(locale)
}

#[must_use]
pub(crate) fn named(locale: Locale, key: RunWords, name: &str) -> String {
    key.say(locale, &[("name", name)])
}

#[must_use]
pub(crate) fn started(locale: Locale, title: &str) -> String {
    RunWords::Started.say(locale, &[("title", title)])
}

#[must_use]
pub(crate) fn refused(locale: Locale, cause: &str) -> String {
    RunWords::Refused.say(locale, &[("cause", cause)])
}

#[must_use]
pub(crate) fn next(locale: Locale, at: &str) -> String {
    RunWords::Next.say(locale, &[("at", at)])
}

#[must_use]
pub(crate) fn last(locale: Locale, ago: Ago) -> String {
    RunWords::Last.say(locale, &[("when", ago_in(locale, ago).as_str())])
}

#[must_use]
pub(crate) fn output_label(locale: Locale, tool: &str, ago: Ago) -> String {
    format!("{tool}, {}", ago_in(locale, ago))
}

#[must_use]
pub(crate) fn agent_label(locale: Locale, name: &str, chosen: bool) -> String {
    if chosen {
        named(locale, RunWords::AgentChosen, name)
    } else {
        name.to_owned()
    }
}

#[cfg(test)]
mod tests {
    use systemprompt_ui_components::locale::parity::assert_parity;

    use super::RunWords;

    #[test]
    fn every_language_answers_every_key_with_the_same_placeholders() {
        assert_parity::<RunWords>();
    }
}
