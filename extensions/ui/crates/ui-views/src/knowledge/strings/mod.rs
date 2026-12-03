//! Every word the knowledge base views show, one table per language, so
//! the view bodies hold none.
//!
//! `DynWork` calls the knowledge base Brain; its words are kept here as
//! it shows them, beside the ones the tree and search add.

use systemprompt_ui_components::locale::{Catalogue, Locale};

mod en;
mod es;
mod fr;
mod nl;

systemprompt_ui_components::catalogue_keys! {
    pub(crate) enum KnowledgeWords {
        Title,
        Description,
        PageTitle,
        PageDescription,
        DocumentColumn,
        Search,
        SearchHint,
        SearchEmpty,
        SearchResults,
        Tree,
        FooterTitle,
        FooterText,
        Access,
        Edit,
        EditLocked,
        EditNoRights,
        Save,
        Cancel,
        Source,
        Editor,
        Mode,
        ModeView,
        ModeMarkdown,
        Language,
        OriginManaged,
        OriginMirror,
        OriginNative,
        MetaType,
        MetaOwner,
        MetaCanon,
        MetaUpdated,
        CanonVerified,
        CanonDraft,
        CanonSource,
        NoticeSaved,
        NoticeSavedText,
        NoticeMirror,
        NoticeMirrorText,
        AccessLede,
        AccessMirror,
        AccessInherited,
        AccessExplicit,
        AccessFromSpace,
        AccessFromDoc,
        AccessRole,
        AccessShare,
        RoleRead,
        RoleEdit,
        Loading,
        OfflineTitle,
        Offline,
        NextOffline,
        DeniedTitle,
        Denied,
        DeniedRule,
        NextDenied,
        FailedTitle,
        NextFailed,
        Retry,
        Spaces,
        TreeEmpty,
        SpaceEmpty,
        ChildrenLoading,
        ChildrenFailed,
        Folder,
        Document,
        OpenNow,
        ReadOnly,
        NewDocument,
        NewFolder,
        NewIn,
        Rename,
        RenameField,
        Trash,
        Restore,
        TrashTitle,
        ShowTrash,
        HideTrash,
        TrashEmpty,
        TrashedFrom,
        MoveList,
        Expand,
        Collapse,
        CmdOpen,
        CmdFocus,
        CmdExpand,
        CmdCollapse,
        CmdNextRow,
        CmdPreviousRow,
        CmdFirstRow,
        CmdLastRow,
        CmdNewDocument,
        CmdNewFolder,
        CmdRename,
        CmdSaveRename,
        CmdCancelRename,
        CmdTrash,
        CmdRestore,
        CmdToggleTrash,
        CmdRetryTree,
        CmdRetryChildren,
        Ask,
        Clear,
        Searching,
        ResultCount,
        ResultIn,
        TextOnly,
        Filters,
        ShowFilters,
        HideFilters,
        AllSpaces,
        AnyLanguage,
        AnswerTitle,
        Asking,
        Sources,
        Citation,
        NotFoundTitle,
        NotFound,
        AnswerFailed,
        CmdAsk,
        CmdClear,
        CmdOpenResult,
        CmdNextResult,
        CmdPreviousResult,
        CmdToggleFilters,
        CmdToggleSpace,
        CmdPickLanguage,
        CmdAnyLanguage,
        CmdRetrySearch,
    }
}

impl Catalogue for KnowledgeWords {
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
    word: KnowledgeWords,
    locale: Locale,
    (name, value): (&'static str, &str),
) -> String {
    word.say(locale, &[(name, value)])
}

pub(crate) fn two(word: KnowledgeWords, locale: Locale, args: [(&'static str, &str); 2]) -> String {
    word.say(locale, &args)
}

#[cfg(test)]
mod tests {
    use super::KnowledgeWords;
    use systemprompt_ui_components::locale::parity::assert_parity;

    #[test]
    fn every_language_answers_every_key_with_the_same_placeholders() {
        assert_parity::<KnowledgeWords>();
    }
}
