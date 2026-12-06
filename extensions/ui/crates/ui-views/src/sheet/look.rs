//! The grid's inks, read once from the theme: the cell rule, the header
//! fill, the range wash, the active cell's edge and an error's ink; a stored
//! cell look's tone as the theme draws it, and a styled cell's words.

use systemprompt_ui_components::focus;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::text::Span;
use systemprompt_ui_components::theme::rune::{Color, El, rich};
use systemprompt_ui_components::typography::TextRole;

use super::style::{CellLook, CellRule, CellTone};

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

// Why: a stored colour is drawn as the theme's tone nearest it, the status
// pair's wash for a fill and its ink for text, so a cell stays legible in
// either theme.
pub(crate) const fn tone(t: &Tokens, tone: CellTone, fill: bool) -> Color {
    let c = &t.kit.c;
    let state = match tone {
        CellTone::Neutral => return if fill { c.surface_weak } else { c.text_muted },
        CellTone::Red => &c.danger,
        CellTone::Amber => &c.warning,
        CellTone::Green => &c.success,
        CellTone::Blue => &c.info,
    };
    if fill { state.bg } else { state.fg }
}

// Why: a struck cell is drawn faint, as the editor draws a struck span,
// since a span carries no strike line.
pub(crate) fn styled(t: &Tokens, size: SizeClass, text: String, look: CellLook) -> El {
    let c = &t.kit.c;
    let mut span = Span::new(0, text.len());
    if look.face.bold {
        span = span.bold();
    }
    if look.face.italic {
        span = span.italic();
    }
    if matches!(look.rule, CellRule::Underline | CellRule::Both) {
        span = span.underline(c.text_base);
    }
    if matches!(look.rule, CellRule::Strike | CellRule::Both) {
        span = span.color(c.text_faint);
    }
    let ink = look
        .ink
        .map_or_else(|| TextRole::Body.ink(t), |i| tone(t, i, false));
    rich(text, vec![span])
        .font(TextRole::Body.style(t, size))
        .color(ink)
        .truncate()
}
