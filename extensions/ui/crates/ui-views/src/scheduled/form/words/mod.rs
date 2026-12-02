//! Every word the routine form shows, one table per language, so the view
//! bodies hold none.

use systemprompt_ui_components::locale::{Catalogue, Locale};

mod en;
mod es;
mod fr;
mod nl;

systemprompt_ui_components::catalogue_keys! {
    /// A word or sentence the routine form draws.
    pub(crate) enum RoutineFormWords {
        TitleCreate,
        TitleEdit,
        Description,
        Name,
        NamePlaceholder,
        Prompt,
        PromptPlaceholder,
        Agent,
        AgentDefault,
        Model,
        ModelDefault,
        When,
        TriggerManual,
        TriggerDaily,
        TriggerWeekdays,
        TriggerWeekly,
        TriggerMonthly,
        TriggerInterval,
        TriggerCron,
        TriggerOnce,
        Time,
        TimeHint,
        Days,
        Sunday,
        Monday,
        Tuesday,
        Wednesday,
        Thursday,
        Friday,
        Saturday,
        Day,
        Every,
        Minutes,
        Hours,
        Cron,
        CronHint,
        CronEquivalent,
        Zone,
        OnceAt,
        Next,
        NextNone,
        NextAt,
        Late,
        Where,
        Local,
        LocalText,
        Cloud,
        CloudText,
        CloudChecking,
        CloudUnavailable,
        Inputs,
        Outputs,
        Credentials,
        CredentialsEmpty,
        CredentialExpired,
        CredentialMissing,
        ManageCredentials,
        Active,
        ActiveHint,
        Attention,
        Cancel,
        Save,
        Saving,
        Dirty,
        DiscardTitle,
        DiscardText,
        DiscardConfirm,
        DiscardKeep,
        Loading,
        Offline,
        Refused,
        Failed,
        Retry,
        SaveFailed,
        ErrName,
        ErrPrompt,
        ErrAgent,
        ErrTime,
        ErrDays,
        ErrDay,
        ErrCronEmpty,
        ErrCronCount,
        ErrCronMinute,
        ErrCronHour,
        ErrCronDay,
        ErrCronMonth,
        ErrCronWeekday,
        ErrCronNever,
        ErrInterval,
        ErrZone,
        ErrOncePast,
        ErrCloud,
        ErrRowName,
        ErrRows,
        ErrCredentials,
        CmdSave,
        CmdCancel,
        CmdDiscard,
        CmdKeep,
        CmdManual,
        CmdDaily,
        CmdCron,
        CmdOnce,
        CmdMonday,
        CmdHours,
        CmdAgents,
        CmdDefaultAgent,
        CmdModels,
        CmdDefaultModel,
        CmdUtc,
        CmdCloud,
        CmdFirstCredential,
        CmdActive,
        CmdAddInput,
        CmdRemoveInput,
        CmdAddOutput,
        CmdRemoveOutput,
        CmdManage,
        CmdRetry,
    }
}

impl Catalogue for RoutineFormWords {
    fn text(self, locale: Locale) -> &'static str {
        match locale {
            Locale::En => en::text(self),
            Locale::Es => es::text(self),
            Locale::Fr => fr::text(self),
            Locale::Nl => nl::text(self),
        }
    }
}

pub(crate) fn one(
    word: RoutineFormWords,
    locale: Locale,
    (name, value): (&'static str, &str),
) -> String {
    word.say(locale, &[(name, value)])
}

#[cfg(test)]
mod tests {
    use super::RoutineFormWords;
    use systemprompt_ui_components::locale::parity::assert_parity;

    #[test]
    fn every_language_answers_every_key_with_the_same_placeholders() {
        assert_parity::<RoutineFormWords>();
    }
}
