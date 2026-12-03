//! Every word the Messages and Members destinations show, one table
//! per language, so the view bodies hold none.

use systemprompt_ui_components::locale::{Catalogue, Locale};

mod en;
mod es;
mod fr;
mod nl;

systemprompt_ui_components::catalogue_keys! {
    /// A word the Messages and Members destinations draw.
    pub(crate) enum BizWords {
        Retry,
        Refresh,
        ReadFailed,
        ActionFailed,
        Messages,
        Send,
        Conversations,
        NoMessages,
        PickConversation,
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
        GroupsSection,
        DirectSection,
        AgentsSection,
        AgentConversationsSection,
        PeopleSection,
        NewGroup,
        BrowseGroups,
        Join,
        Joined,
        Leave,
        AddMember,
        Public,
        Private,
        AgentOnly,
        AgentBadge,
        GroupName,
        Invite,
        Create,
        Cancel,
        SearchPeople,
        NoGroups,
        NoDirect,
        NoAgents,
        NoAgentConversations,
        NoPeople,
        NoPublicGroups,
        ReaderNotice,
        Continue,
        TurnsLeft,
        MemberCount,
        AgentThinking,
        SystemAgentUnavailable,
        SystemTurnBudgetSpent,
        ShareTo,
        CardSession,
        CardDocument,
        CardApproval,
        CloseThread,
        CloseBrowse,
        StartDirectMessage,
        OpenSharedItem,
        OpenGroupReference,
        BadGroupName,
        AgentOnlyNeedsAgent,
        OpeningMessage,
        OpeningHint,
        Members,
        SearchMembers,
        MessageAction,
        MessageNamed,
        MembersDenied,
        MembersOffline,
        NoMembers,
        MembersNoPeople,
        MembersNoAgents,
        SelectedCount,
        StartGroup,
        ClearSelection,
        Opening,
        CmdMessageFirst,
        CmdToggleFirst,
        LeaveConfirm,
        LoadEarlier,
        LoadingEarlier,
        ThreadNotFound,
        ThreadForbidden,
        CardNotHere,
        ErrNotAMember,
        ErrNotAChannel,
        ErrChannelExists,
        ErrUnknownMember,
        ErrUnknownAgent,
        ErrInvalid,
        ErrForbidden,
        ErrNotFound,
        ErrNotAuthor,
        ErrNotCreator,
        ErrShareRefused,
        ErrNoAccount,
        ErrUnreachable,
        ErrNotServed,
        ErrGeneric,
        Today,
        Yesterday,
        ComposerTo,
        PaneHint,
        AllRead,
        PeopleFailed,
        LoadingPeople,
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
