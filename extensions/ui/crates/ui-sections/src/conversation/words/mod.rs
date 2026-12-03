//! Every sentence the Conversation section itself says, one table per
//! language: the failures it names and what a host cannot serve.

use systemprompt_ui_components::locale::{Catalogue, Locale};

mod en;
mod es;
mod fr;
mod nl;

systemprompt_ui_components::catalogue_keys! {
    /// A sentence the Conversation section says.
    pub enum ConversationSay {
        WithheldHere,
        CanRename,
        CanArchive,
        CanDelete,
        CanStop,
        CanCopy,
        CanArtifacts,
        CanMentions,
        CanAttachments,
        CanModels,
        CanEffort,
        CanCommands,
        CanQuestions,
        CanReviews,
        CanRetry,
        CanEditResend,
        CanRevert,
        Unreachable,
        Gone,
        NoAgent,
    }
}

impl Catalogue for ConversationSay {
    fn text(self, locale: Locale) -> &'static str {
        match locale {
            Locale::En => en::text(self),
            Locale::Es => es::text(self),
            Locale::Fr => fr::text(self),
            Locale::Nl => nl::text(self),
        }
    }
}
