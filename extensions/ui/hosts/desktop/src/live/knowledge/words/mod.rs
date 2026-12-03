//! Every word the Brain destination's host side shows, one table per
//! language: the failures it names and the few labels it lends the page.

use systemprompt_ui_views::components::locale::{Catalogue, Locale};

mod en;
mod es;
mod fr;
mod nl;

systemprompt_ui_views::components::catalogue_keys! {
    /// A word or sentence the Brain host side draws.
    pub enum KnowledgeHostWords {
        Title,
        Console,
        Downloading,
        DownloadingBytes,
        CancelDownload,
        Unwritable,
        NotCreatedSpace,
        Access,
        CloseAccess,
        AddFile,
        Untitled,
        NewFolder,
        NotChanged,
        NotCreated,
        NotUploaded,
        NotDownloaded,
        LastCopy,
        SignedOut,
        Offline,
        Denied,
        NotFound,
        Conflict,
        Invalid,
        InvalidMove,
        AssetRefused,
        TooLarge,
        SearchUnavailable,
        AnswerUnavailable,
        Unreadable,
        Failed,
    }
}

impl Catalogue for KnowledgeHostWords {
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
    use super::KnowledgeHostWords;
    use systemprompt_ui_views::components::locale::parity::assert_parity;

    #[test]
    fn every_language_answers_every_key_with_the_same_placeholders() {
        assert_parity::<KnowledgeHostWords>();
    }
}
