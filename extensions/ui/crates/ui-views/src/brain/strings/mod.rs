//! Every word the Brain page shows, one table per language, so the view
//! bodies hold none.

use systemprompt_ui_components::locale::{Catalogue, Locale};

mod en;
mod es;
mod fr;
mod nl;
mod say;

pub use say::origin;
pub(crate) use say::{
    decided, deciding, decision, description, fact_meta, failure, from, invalid_search, layout,
    named, next, pending, saved, timeline_label,
};

systemprompt_ui_components::catalogue_keys! {
    /// A word or sentence the Brain page draws.
    pub(crate) enum BrainWords {
        Brain,
        Facts,
        Loading,
        Search,
        SearchHint,
        Filters,
        LoadMore,
        MoreToLoad,
        FactDescription,
        PinnedDescription,
        Retry,
        NextLoad,
        Empty,
        NoMatches,
        Unavailable,
        OfflineTitle,
        Offline,
        Saved,
        DeniedTitle,
        Denied,
        NextDenied,
        AskAccess,
        InvalidSearch,
        WithheldTitle,
        Withheld,
        NextWithheld,
        DetachedTitle,
        Detached,
        NextDetached,
        DisabledTitle,
        Disabled,
        NextDisabled,
        Fact,
        FactLoading,
        CloseFact,
        Source,
        Recorded,
        Fields,
        Timeline,
        NoTimeline,
        TimelineLabel,
        Proposals,
        Accept,
        Reject,
        Accepting,
        Rejecting,
        Approved,
        Rejected,
        RefusedTitle,
        NextRefused,
        PendingOne,
        PendingOther,
        From,
        FactMeta,
        Named,
        FailNoInstance,
        FailUnconfirmed,
        FailDisabled,
        FailNotFound,
        FailForbidden,
        FailTombstoned,
        FailConflict,
        FailInvalid,
        FailSignedOut,
        FailRateLimited,
        FailUnreachable,
        FailUnexpected,
        NextSignedOut,
        NextRefresh,
        NextConflict,
        NextTurnOn,
        NextInvalid,
        NextMoment,
        Entered,
        FromSession,
        FromDocument,
        FromComment,
        FromRun,
        AcrossSessions,
        FromSystem,
        CmdToggleFilter,
        CmdClearFilters,
        CmdReload,
        CmdOpenInstance,
        CmdAsk,
        OpenFact,
        Confirm,
        Confirming,
        Remove,
        Removing,
        RemoveAsk,
        Keep,
        Pin,
        Unpin,
        ChangeRefusedTitle,
        NextChangeRefused,
        View,
        Cards,
        Graph,
        GraphLabel,
        GraphHint,
        CmdConfirm,
        CmdPin,
        CmdRemove,
        CmdRemoveYes,
        CmdKeep,
        CmdShowCards,
        CmdShowGraph,
        CmdClearGraph,
    }
}

impl Catalogue for BrainWords {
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
    use super::BrainWords;
    use systemprompt_ui_components::locale::parity::assert_parity;

    #[test]
    fn every_language_answers_every_key_with_the_same_placeholders() {
        assert_parity::<BrainWords>();
    }
}
