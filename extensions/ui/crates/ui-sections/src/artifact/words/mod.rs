//! Every sentence the Artifacts section says, one table per language: the
//! controls of an inline artifact, its kinds, and why a request failed.

use systemprompt_ui_components::locale::{Catalogue, Locale};

mod en;
mod es;
mod fr;
mod nl;

systemprompt_ui_components::catalogue_keys! {
    pub enum ArtifactSay {
        Expand,
        Collapse,
        OpenInPane,
        Copy,
        Copied,
        Filter,
        ClearFilter,
        NoMatch,
        SortedAsc,
        SortedDesc,
        Submit,
        Sending,
        Sent,
        NotSent,
        Stale,
        Withheld,
        Unreadable,
        Retry,
        Required,
        KindText,
        KindTable,
        KindList,
        KindChart,
        KindForm,
        Version,
        Count,
        CountOne,
        ListTitle,
        Empty,
        Loading,
        More,
        Edit,
        Save,
        Cancel,
        Saving,
        Saved,
        AddItem,
        AddRow,
        RemoveItem,
        RemoveRow,
        EditRow,
        Tick,
        Untick,
        Versions,
        VersionsTitle,
        Preview,
        Restore,
        BackToLatest,
        ShowingVersion,
        NotHeld,
        Current,
        KindMetrics,
        KindDashboard,
        KindImage,
        StaleEdit,
        Unwritable,
        Invalid,
        Untold,
        Dismiss,
        NestedBlock,
        TellHead,
        TellTicked,
        TellUnticked,
        TellRenamed,
        TellAdded,
        TellRemoved,
        TellCell,
        TellRowAdded,
        TellRowRemoved,
        TellText,
        TellRestored,
        TellMore,
    }
}

impl Catalogue for ArtifactSay {
    fn text(self, locale: Locale) -> &'static str {
        match locale {
            Locale::En => en::text(self),
            Locale::Es => es::text(self),
            Locale::Fr => fr::text(self),
            Locale::Nl => nl::text(self),
        }
    }
}
