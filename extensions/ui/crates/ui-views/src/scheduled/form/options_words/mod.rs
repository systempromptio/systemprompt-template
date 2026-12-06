//! Every word the routine form's options show, one table per language.

use systemprompt_ui_components::locale::{Catalogue, Locale};

use crate::scheduled::form::options_validate::OptionProblem;

mod en;
mod es;
mod fr;
mod nl;

systemprompt_ui_components::catalogue_keys! {
    pub(crate) enum OptionWords {
        Title,
        NotServed,
        Workspace,
        Folder,
        FolderNone,
        FolderChoose,
        FolderChange,
        FolderChoosing,
        FolderWithheld,
        Repository,
        RepositoryPlaceholder,
        Branch,
        Size,
        SizeStandard,
        SizeLarge,
        SizeLargeUnavailable,
        Permissions,
        PermAsk,
        PermBypass,
        PermBypassWarning,
        Notify,
        NotifyEvery,
        NotifyFailures,
        NotifyNever,
        Connectors,
        ConnectorsHelp,
        ConnectorsEmpty,
        ConnectorName,
        ConnectorUrl,
        ConnectorHeader,
        ConnectorSecret,
        AddConnector,
        Remove,
        Variables,
        VariablesHelp,
        VariablesEmpty,
        VariableName,
        VariableSecret,
        AddVariable,
        NoSecrets,
        Retry,
        RetryHint,
        RetryAttempts,
        RetryMinutes,
        Check,
        CheckWithheld,
        Event,
        EventServer,
        EventName,
        EventWithheld,
        FieldOn,
        ErrFolder,
        ErrRepository,
        ErrConnectorName,
        ErrConnectorSecret,
        ErrConnectorUrl,
        ErrConnectorsRepeated,
        ErrTooMany,
        ErrVariableName,
        ErrVariableSecret,
        ErrVariablesRepeated,
        ErrSize,
        ErrRetryAttempts,
        ErrRetryMinutes,
        ErrFieldRequired,
        ErrFieldChoice,
        ErrFieldUnavailable,
    }
}

impl Catalogue for OptionWords {
    fn text(self, locale: Locale) -> &'static str {
        match locale {
            Locale::En => en::text(self),
            Locale::Es => es::text(self),
            Locale::Fr => fr::text(self),
            Locale::Nl => nl::text(self),
        }
    }
}

// Why: an option's problem in the person's language.
pub(crate) fn problem(locale: Locale, problem: &OptionProblem) -> String {
    let word = match problem {
        OptionProblem::ConnectorsRepeated(names) => {
            return OptionWords::ErrConnectorsRepeated.say(locale, &[("names", &names.join(", "))]);
        },
        OptionProblem::VariablesRepeated(names) => {
            return OptionWords::ErrVariablesRepeated.say(locale, &[("names", &names.join(", "))]);
        },
        OptionProblem::TooMany(max) => {
            return OptionWords::ErrTooMany.say(locale, &[("max", &max.to_string())]);
        },
        OptionProblem::FieldUnavailable(reason) => {
            return OptionWords::ErrFieldUnavailable.say(locale, &[("reason", reason)]);
        },
        OptionProblem::FolderRequired => OptionWords::ErrFolder,
        OptionProblem::RepositoryHttps => OptionWords::ErrRepository,
        OptionProblem::ConnectorName => OptionWords::ErrConnectorName,
        OptionProblem::ConnectorSecret => OptionWords::ErrConnectorSecret,
        OptionProblem::ConnectorUrl => OptionWords::ErrConnectorUrl,
        OptionProblem::VariableName => OptionWords::ErrVariableName,
        OptionProblem::VariableSecret => OptionWords::ErrVariableSecret,
        OptionProblem::SizeUnavailable => OptionWords::ErrSize,
        OptionProblem::RetryAttempts => OptionWords::ErrRetryAttempts,
        OptionProblem::RetryMinutes => OptionWords::ErrRetryMinutes,
        OptionProblem::FieldRequired => OptionWords::ErrFieldRequired,
        OptionProblem::FieldChoice => OptionWords::ErrFieldChoice,
    };
    word.text(locale).to_owned()
}

#[cfg(test)]
mod tests {
    use super::OptionWords;
    use systemprompt_ui_components::locale::parity::assert_parity;

    #[test]
    fn every_language_answers_every_key_with_the_same_placeholders() {
        assert_parity::<OptionWords>();
    }
}
