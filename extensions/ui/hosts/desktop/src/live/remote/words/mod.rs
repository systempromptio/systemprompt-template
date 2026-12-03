//! Every word the window itself says of remote control, one table per
//! language, so the host holds none.

use systemprompt_ui_views::components::locale::{Catalogue, Locale};

mod en;
mod es;
mod fr;
mod nl;

systemprompt_ui_views::components::catalogue_keys! {
    /// A word the window draws for remote control outside its page.
    pub enum RemoteHostWords {
        Title,
        Scroll,
    }
}

impl Catalogue for RemoteHostWords {
    fn text(self, locale: Locale) -> &'static str {
        match locale {
            Locale::En => en::text(self),
            Locale::Es => es::text(self),
            Locale::Fr => fr::text(self),
            Locale::Nl => nl::text(self),
        }
    }
}
