//! Every word the cloud chat shows, one table per language, so the view
//! bodies hold none.

use systemprompt_ui_components::locale::{Catalogue, Locale};

mod en;
mod es;
mod fr;
mod nl;

systemprompt_ui_components::catalogue_keys! {
    pub(crate) enum CloudChatWords {
        Title,
        Back,
        You,
        Cloud,
        Working,
        Withdrawn,
        Withdraw,
        Draft,
        DraftHint,
        Send,
        Loading,
        Empty,
        Waiting,
        Unavailable,
        Refused,
        Unpaid,
        Revoked,
        Unreachable,
        Withheld,
        Stranded,
        Gone,
        TryAgain,
        CmdBack,
        CmdSend,
        CmdWithdraw,
        CmdRetry,
    }
}

impl Catalogue for CloudChatWords {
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
    use super::CloudChatWords;
    use systemprompt_ui_components::locale::parity::assert_parity;

    #[test]
    fn every_language_answers_every_key_with_the_same_placeholders() {
        assert_parity::<CloudChatWords>();
    }
}
