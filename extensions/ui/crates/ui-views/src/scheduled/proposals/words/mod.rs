//! Every word a routine proposal card shows, one table per language, so
//! the view bodies hold none.

use systemprompt_ui_components::locale::{Catalogue, Locale};

mod en;
mod es;
mod fr;
mod nl;

systemprompt_ui_components::catalogue_keys! {
    pub(crate) enum ProposalWords {
        CreateTitle,
        CreateNote,
        UpdateTitle,
        UpdateNote,
        DeleteTitle,
        DeleteNote,
        RunTitle,
        RunNote,
        SettingsTitle,
        Schedule,
        Save,
        Delete,
        RunNow,
        Edit,
        DoneEditing,
        RejectReason,
        Reject,
        Cancel,
        Reason,
        ReasonHint,
        Name,
        Instructions,
        NewInstructions,
        Changes,
        Fields,
        ChangeLine,
        FieldLine,
        None,
        On,
        Off,
        FieldRoutine,
        FieldSchedule,
        FieldPlace,
        FieldPermissions,
        FieldFolder,
        FieldConnectors,
        FieldNotify,
        FieldRuns,
        FieldCheck,
        FieldRetry,
        FieldBackground,
        FieldOrigin,
        WarnBypass,
        WarnCommand,
        WarnAsks,
        Missing,
        Credentials,
        ShowInput,
        HideInput,
        Failed,
        Accepted,
        Rejected,
        RejectedWhy,
        CmdAccept,
        CmdEdit,
        CmdCancelEdit,
        CmdOpenReject,
        CmdCancelReject,
        CmdReject,
        CmdToggleInput,
        CmdCredentials,
        CreateWithChat,
        CmdCreateWithChat,
        SetupPrompt,
        FieldEvent,
        FieldCommand,
        WithheldLine,
        CloudWaiting,
        CloudUnavailable,
        RetryValue,
    }
}

impl Catalogue for ProposalWords {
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
    use super::ProposalWords;
    use systemprompt_ui_components::locale::parity::assert_parity;

    #[test]
    fn every_language_answers_every_key_with_the_same_placeholders() {
        assert_parity::<ProposalWords>();
    }
}
