//! Every word the Messages destination shows, one table
//! per language, so the view bodies hold none.

use systemprompt_ui_components::locale::{Catalogue, Locale};

mod en;
mod es;
mod fr;
mod nl;

systemprompt_ui_components::catalogue_keys! {
    /// A word the Messages destination draws.
    pub(crate) enum BizWords {
        Retry,
        Refresh,
        Loading,
        ReadFailed,
        ActionFailed,
        Messages,
        Send,
        Conversations,
        NoConversations,
        NoMessages,
        ComposerLabel,
        Sending,
        AttachOpen,
        RemoveAttachment,
        Unread,
        Edited,
        MessageDeleted,
        You,
        Attachment,
        BackToConversations,
        CmdOpen,
        CmdRemoveAttachment,
        AgentBadge,
        ModeH2h,
        ModeA2h,
        ModeA2a,
        WrittenBy,
        MachineNote,
        MachineEarlier,
        MachineFewer,
        CmdToggleEarlier,
        Members,
        Search,
        SearchMembers,
        MemberPerson,
        MemberGuest,
        MessageAction,
        MessageNamed,
        MembersDenied,
        MembersOffline,
        NoMembers,
        SelectedCount,
        StartGroup,
        GroupNeedsMore,
        ClearSelection,
        LoadMore,
        Opening,
        GroupName,
        BadGroupName,
        CmdMessageFirst,
        CmdToggleFirst,
    }
}

impl Catalogue for BizWords {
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
pub(crate) fn word(locale: Locale, key: BizWords) -> &'static str {
    key.text(locale)
}

#[must_use]
pub(crate) fn say(locale: Locale, key: BizWords, args: &[(&'static str, &str)]) -> String {
    key.say(locale, args)
}

#[cfg(test)]
mod tests {
    use systemprompt_ui_components::locale::Locale;
    use systemprompt_ui_components::locale::parity::assert_parity;

    use super::{BizWords, say};

    #[test]
    fn every_language_answers_every_key_with_the_same_placeholders() {
        assert_parity::<BizWords>();
    }

    #[test]
    fn a_count_is_said_in_each_language() {
        assert_eq!(
            say(Locale::En, BizWords::Unread, &[("count", "3")]),
            "3 unread"
        );
        assert_eq!(
            say(Locale::Fr, BizWords::Unread, &[("count", "3")]),
            "3 non lus"
        );
        assert_eq!(
            say(Locale::Nl, BizWords::Unread, &[("count", "3")]),
            "3 ongelezen"
        );
    }
}
