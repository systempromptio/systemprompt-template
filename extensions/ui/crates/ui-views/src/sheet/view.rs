//! The spreadsheet drawn: the tool row, the formula line, the frozen column
//! headers, the row headers beside the cell area, the sheet tabs, and a
//! notice when the reader may only view.

use systemprompt_ui_components::locale::Catalogue;
use systemprompt_ui_components::surface::{Elevation, fill};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, row};
use systemprompt_ui_components::typography;

use super::bar::{formula_bar, tool_row};
use super::grid::cells;
use super::heads::{column_heads, row_heads};
use super::intent::SheetHost;
use super::model::SheetAccess;
use super::state::SheetState;
use super::tabs::sheet_tabs;
use super::words::SheetWords as W;

pub const SHEET_KEY: &str = "sheet";

// Why: the menus the bar and the tabs open mount in `layer`, the overlay
// the host places at its root.
#[must_use]
pub fn sheet_view<S: SheetHost>(t: &Tokens, s: &SheetState, layer: &mut Vec<El>) -> El {
    let body = row()
        .key("sheet-body")
        .w_full()
        .grow(1.0)
        .min_h(t.layout.space.none)
        .child(row_heads::<S>(t, s))
        .child(cells::<S>(t, s));
    let surface = col()
        .key("sheet-surface")
        .w_full()
        .grow(1.0)
        .min_h(t.layout.space.none)
        .fill(fill(t, Elevation::Raised))
        .child(column_heads::<S>(t, s))
        .child(body);
    let mut frame = col()
        .key(SHEET_KEY)
        .label(W::Grid.text(s.locale))
        .w_full()
        .grow(1.0)
        .min_h(t.layout.space.none);
    if s.access == SheetAccess::View {
        frame = frame.child(
            typography::caption(t, s.size, W::ReadOnly.text(s.locale))
                .key("sheet-read-only")
                .px(t.layout.space.sm),
        );
    }
    if s.comment_withheld {
        frame = frame.child(
            typography::caption(t, s.size, W::CommentWithheld.text(s.locale))
                .key("sheet-comment-withheld")
                .px(t.layout.space.sm),
        );
    }
    frame
        .child(tool_row::<S>(t, s, layer))
        .child(formula_bar::<S>(t, s))
        .child(surface)
        .child(sheet_tabs::<S>(t, s, layer))
}
