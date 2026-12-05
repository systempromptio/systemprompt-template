//! Every word the shell itself shows (home, the drawer, the account line, the
//! launch page), one table per language, so the view bodies hold none.
//!
//! A destination's English label is the registry's (`destinations.tsv`).

use systemprompt_ui_components::locale::{Catalogue, Locale};

use crate::route::Destination;

mod en;
mod es;
mod fr;
mod nl;

systemprompt_ui_components::catalogue_keys! {
    pub(crate) enum ShellWords {
        NewChat,
        ChatNotOffered,
        NoAgent,
        Listening,
        Search,
        SearchSessions,
        Sessions,
        Recent,
        Sections,
        Settings,
        SignedIn,
        Synced,
        Reconnecting,
        Offline,
        NotSynced,
        Hello,
        Starting,
        NeedsYou,
        Waiting,
        Notices,
        Inbox,
        Notification,
        Request,
        Approvals,
        Runs,
        Schedules,
        Governance,
        Documents,
        Remote,
        SignIn,
        Home,
        StartRun,
        Run,
        Back,
        OpenNavigation,
        LabelWaiting,
        Brain,
        Fact,
        Decision,
        Agents,
        Navigation,
        Dismiss,
        TryAgain,
        Refresh,
        YouAreOffline,
        CouldNotLoad,
        LoadingWhat,
        ShownFrom,
        ReconnectingTry,
        OfflineWaits,
        MarkAllRead,
        HelloName,
        All,
        ShowConversationsWith,
        PastConversations,
        WhatPastConversations,
        NoConversations,
        StartOneAbove,
        ShowMore,
        WhatAgents,
        NoAgentAvailable,
        AgentsAppear,
        Dictate,
        StopDictation,
    }
}

impl ShellWords {
    // Why: a destination's name, the same in the drawer, on home and in the bar.
    #[must_use]
    pub(crate) const fn of(destination: Destination) -> Self {
        match destination {
            Destination::Approvals => Self::Approvals,
            Destination::Inbox => Self::Inbox,
            Destination::Runs => Self::Runs,
            Destination::Schedules => Self::Schedules,
            Destination::Governance => Self::Governance,
            Destination::Brain => Self::Brain,
            Destination::Documents => Self::Documents,
            Destination::Preferences => Self::Settings,
        }
    }
}

impl Catalogue for ShellWords {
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
    use super::ShellWords;
    use systemprompt_ui_components::locale::parity::assert_parity;

    #[test]
    fn every_language_answers_every_key_with_the_same_placeholders() {
        assert_parity::<ShellWords>();
    }
}
