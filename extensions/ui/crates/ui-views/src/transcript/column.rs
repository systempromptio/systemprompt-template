//! The reading column every row sits in: centred, at most a comfortable line
//! length wide on a desktop window, and the full width less a gutter on a
//! phone. The composer dock uses the same column, so the two line up.

use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, row};

use systemprompt_ui_components::size_class::SizeClass;

// Why: the column's widest measure, in the theme's tall rows (18 of 40 pt
// rows is the 720 pt line the ruling names). The theme declares no reading
// width yet; reported in the hand-off for the theme crate.
pub const READING_WIDTH_IN_ROWS: f32 = 18.0;

#[must_use]
pub fn reading_width(t: &Tokens) -> f32 {
    t.layout.row_tall * READING_WIDTH_IN_ROWS
}

// Why: 16 pt each side on a phone, the space scale's medium step; a wider
// window gives the column more air before it reaches its measure.
#[must_use]
pub fn gutter(t: &Tokens, size: SizeClass) -> f32 {
    if size.is_compact() {
        t.layout.space.md
    } else {
        t.layout.space.xl
    }
}

#[must_use]
pub fn reading_column(t: &Tokens, size: SizeClass, key: impl Into<String>, child: El) -> El {
    row()
        .key(key)
        .w_full()
        .justify_center()
        .px(gutter(t, size))
        .child(
            col()
                .key("column")
                .w_full()
                .max_w(reading_width(t))
                .shrink()
                .min_w(t.layout.space.none)
                .child(child),
        )
}
