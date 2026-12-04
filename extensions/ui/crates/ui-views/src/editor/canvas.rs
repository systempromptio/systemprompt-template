//! The canvas: the document as a page on a raised surface, centred at a
//! reading measure on the app surface, the editor in it scrolling on its
//! own; and the mode switch on a row of its own when the reader may not
//! edit, the reason beside it, or while the session is still joining.

use systemprompt_ui_components::layout::edge;
use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::surface::{Elevation, Surface, content};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, el, row};
use systemprompt_ui_components::typography;

use crate::drive::PREVIEW_MEASURE;
use crate::drive::workspace::{ModeSend, doc_mode_switch};

pub(super) const CANVAS_KEY: &str = "editor-canvas";
pub(super) const PAGE_KEY: &str = "editor-page";

pub(super) fn page(t: &Tokens, size: SizeClass, body: El) -> El {
    let s = &t.layout.space;
    let (gutter, inset) = if size.is_compact() {
        (s.xs, s.md)
    } else {
        (s.xl, s.xxl)
    };
    let sheet = Surface::new(PAGE_KEY)
        .elevation(Elevation::Raised)
        .child(body)
        .build(t)
        .w_full()
        .max_w(PREVIEW_MEASURE + inset + inset)
        .grow(1.0)
        .min_h(s.none)
        .padding(inset);
    content(
        t,
        col()
            .key(CANVAS_KEY)
            .w_full()
            .grow(1.0)
            .min_h(s.none)
            .padding(gutter)
            .items_center()
            .child(sheet),
    )
}

/// The document's one Read or Edit switch on a row of its own, with why
/// Edit is held back when `reason` says so.
pub fn doc_mode_bar<S: 'static>(
    t: &Tokens,
    (locale, size): (Locale, SizeClass),
    (flags, reason): ((bool, bool), Option<String>),
    pick: ModeSend<S>,
) -> El {
    let s = &t.layout.space;
    let lead = reason.map_or_else(
        || el().grow(1.0),
        |words| {
            typography::meta(t, size, words)
                .key("editor-mode-reason")
                .grow(1.0)
                .shrink()
                .min_w(s.none)
                .wrap()
        },
    );
    row()
        .key("editor-mode-bar")
        .w_full()
        .min_h(size.bar_height(t))
        .px(s.sm)
        .gap(s.sm)
        .center_y()
        .border_sides([s.none, s.none, edge(t), s.none], t.kit.c.border_base)
        .child(lead)
        .child(doc_mode_switch(t, locale, flags, pick))
}
