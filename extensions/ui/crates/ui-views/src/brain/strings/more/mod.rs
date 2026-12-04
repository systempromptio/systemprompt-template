//! The Brain's words for its wired reads and governing actions, one table per
//! language.

use systemprompt_ui_components::locale::{Catalogue, Locale};

mod en;
mod es;
mod fr;
mod nl;

systemprompt_ui_components::catalogue_keys! {
    pub(crate) enum MoreWords {
        ReadRefused,
        OverviewIntro,
        RecalledRecently,
        Disputed,
        ColFacts,
        NeverRecalledTitle,
        NeverRecalledWhy,
        NeverRecalledNext,
        OpenItsFacts,
        InUse,
        OverviewEmptyTitle,
        FactsIntro,
        GraphIntro,
        GraphEmptyTitle,
        GraphEmpty,
        SubjectsOne,
        SubjectsOther,
        LinksOne,
        LinksOther,
        GraphCount,
        GraphCountCut,
        Unsorted,
        GraphFind,
        GraphFindHint,
        Depth,
        DepthOne,
        DepthTwo,
        Layout,
        Clustered,
        Radial,
        Fit,
        GraphFilters,
        SubjectFacts,
        SubjectNone,
        BackToGraph,
        ActivityIntro,
        CorrectedWord,
        CitedWord,
        MoreRecalls,
        NothingHeld,
        NothingGiven,
        FactsHeld,
        Resolve,
        ResolveAsk,
        ResolveNote,
        Uphold,
        Dismiss,
        Resolving,
        Cancel,
        ResolveRefused,
        DisputeSaid,
        Replay,
        ReplayTitle,
        ReplaySaid,
        ReplayFailed,
        Close,
        FieldOptional,
        HintDate,
        HintNumber,
        HintEntity,
        HintChoice,
        Yes,
        No,
        FixedField,
        FormSubjectOf,
        FormPickKind,
        EditFields,
        SaveFields,
        Saving,
        Erase,
        Erasing,
        EraseAsk,
        EraseYes,
        EditRefused,
        CmdMoreRecalls,
        CmdTopic,
        CmdGraphKind,
        CmdGraphTopic,
        CmdDepthOne,
        CmdDepthTwo,
        CmdClustered,
        CmdRadial,
        CmdGraphFind,
        CmdGraphFit,
        CmdCloseSubject,
        CmdAskResolve,
        CmdUphold,
        CmdDismiss,
        CmdCancelResolve,
        CmdReplay,
        CmdCloseReplay,
        CmdAskErase,
        CmdErase,
        CmdEditFields,
        CmdSaveFields,
        CmdCancelEdit,
        CmdFormFlag,
        CmdEditFlag,
        Today,
        Yesterday,
        AllStatuses,
        FactsHeldOne,
        SessionLine,
        OpenKindFacts,
        KindRates,
    }
}

impl Catalogue for MoreWords {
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
    use super::MoreWords;
    use systemprompt_ui_components::locale::parity::assert_parity;

    #[test]
    fn every_language_answers_every_key_with_the_same_placeholders() {
        assert_parity::<MoreWords>();
    }
}
