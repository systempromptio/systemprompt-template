//! Every word the live session draws, one table per language, so the view
//! bodies hold none.

use systemprompt_ui_components::locale::{Catalogue, Locale};

mod en;
mod es;
mod fr;
mod nl;

systemprompt_ui_components::catalogue_keys! {
    /// A word or sentence the live session draws.
    pub(crate) enum CollabWords {
        Connecting,
        Saved,
        Saving,
        Unsaved,
        Contended,
        CatchingUp,
        Reconnecting,
        Offline,
        OfflineWaiting,
        Refused,
        RefusedCause,
        AccessChanged,
        AccessChangedCause,
        Revoked,
        RevokedCause,
        Unavailable,
        UnavailableCause,
        ReadOnly,
        CommentOnly,
        TryNow,
        HereNow,
        MoreHere,
        Editing,
        Commenting,
        Viewing,
        Face,
        FacePlace,
        Assistant,
        CaretHere,
        CmdRetry,
        CmdFollow,
    }
}

impl Catalogue for CollabWords {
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
    use super::CollabWords;
    use systemprompt_ui_components::locale::parity::assert_parity;

    #[test]
    fn every_language_answers_every_key_with_the_same_placeholders() {
        assert_parity::<CollabWords>();
    }
}
