//! The grid's inks, read once from the theme: the cell rule, the header
//! fill, the range wash, the active cell's edge and an error's ink.

use systemprompt_ui_components::focus;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::Color;

// Why: the colours the grid draws with, read once a frame.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Inks {
    pub(crate) rule: Color,
    pub(crate) head: Color,
    pub(crate) range: Color,
    pub(crate) active: Color,
    pub(crate) error: Color,
}

pub(crate) const fn inks(t: &Tokens) -> Inks {
    let c = &t.kit.c;
    Inks {
        rule: c.border_muted,
        head: c.layer_01,
        range: t.colors.selection,
        active: focus::color(t),
        error: c.danger.fg,
    }
}
