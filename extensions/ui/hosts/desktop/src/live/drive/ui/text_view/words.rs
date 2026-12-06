//! What the text viewer says in place of a text too large to draw.

use systemprompt_ui_views::components::locale::{Catalogue, Locale};

systemprompt_ui_views::components::catalogue_keys! {
    pub(super) enum TextViewWords {
        TooLarge,
    }
}

impl Catalogue for TextViewWords {
    fn text(self, locale: Locale) -> &'static str {
        match (self, locale) {
            (Self::TooLarge, Locale::En) => "Too large to preview. Download it to read it.",
            (Self::TooLarge, Locale::Es) => {
                "Demasiado grande para la vista previa. Descárgalo para leerlo."
            },
            (Self::TooLarge, Locale::Fr) => {
                "Trop volumineux pour l’aperçu. Téléchargez-le pour le lire."
            },
            (Self::TooLarge, Locale::Nl) => {
                "Te groot voor een voorbeeld. Download het om het te lezen."
            },
        }
    }
}
