//! A button's leading glyph, held by identity so two props compare equal
//! when they draw the same glyph.

use systemprompt_ui_theme::rune::Icon;

/// A button's leading glyph, compared by identity: one static per glyph.
#[derive(Clone, Copy)]
pub struct Glyph(pub(super) &'static Icon);

impl Glyph {
    pub(crate) const fn new(icon: &'static Icon) -> Self {
        Self(icon)
    }

    pub(crate) const fn icon(self) -> &'static Icon {
        self.0
    }
}

impl PartialEq for Glyph {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::eq(self.0, other.0)
    }
}

impl Eq for Glyph {}

impl std::fmt::Debug for Glyph {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.0.name)
    }
}
