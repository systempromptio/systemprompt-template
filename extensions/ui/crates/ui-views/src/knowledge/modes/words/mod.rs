//! Every word the document modes shows, one table per language, so the view
//! bodies hold none.

use systemprompt_ui_components::locale::{Catalogue, Locale};

mod en;
mod es;
mod fr;
mod nl;

systemprompt_ui_components::catalogue_keys! {
    /// A word or sentence the document modes draw.
    pub(crate) enum ModesWords {
        Mode,
        Read,
        Edit,
        Source,
        NoRights,
        Locked,
        Trashed,
        Offline,
        CmdRead,
        CmdEdit,
        CmdSource,
    }
}

impl Catalogue for ModesWords {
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
    use super::ModesWords;
    use systemprompt_ui_components::locale::parity::assert_parity;

    #[test]
    fn every_language_answers_every_key_with_the_same_placeholders() {
        assert_parity::<ModesWords>();
    }
}
