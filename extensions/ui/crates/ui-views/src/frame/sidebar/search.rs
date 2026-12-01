//! The sidebar's search row: the caller's field and its filter, placed.

use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, row};

use super::super::strings;

// Why: the field and its filter are the caller's (their state is the
// host's); the sidebar only places them.
pub(super) fn search(t: &Tokens, field: Option<El>, filter: Option<El>) -> El {
    let s = &t.layout.space;
    let mut slot = row()
        .key("search")
        .role("search")
        .label(strings::SEARCH)
        .w_full()
        .px(s.xs)
        .pt(s.xxs)
        .gap(s.xs)
        .center_y();
    if let Some(field) = field {
        slot = slot.child(
            col()
                .key("search-field")
                .grow(1.0)
                .shrink()
                .min_w(s.none)
                .child(field),
        );
    }
    if let Some(filter) = filter {
        slot = slot.child(filter);
    }
    slot
}
