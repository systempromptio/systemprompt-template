//! The knowledge page on the page scaffold: its title and one line with the
//! open document's actions at the trailing edge, then three columns behind
//! the page's gutter: the search over the tree at the list width, the open
//! document growing into the rest, and the access panel at its own width
//! while it is open, a hairline between each and each scrolling on its own.
//! In a pane or at the compact size the three stack and the page scrolls.

use systemprompt_ui_components::layout::hairline;
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::page::{LIST_WIDTH, Page, Place, is_tight};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, ScrollSpec, col, row};

use super::strings::KnowledgeWords as W;

pub const KNOWLEDGE_PAGE_KEY: &str = "knowledge-page";

// Why: a grant reads a person's name, a level and where it comes from on
// one line at this width.
pub const ACCESS_WIDTH: f32 = 360.0;

systemprompt_ui_components::opaque_debug!(KnowledgeColumns);

/// The page's parts, each drawn by its own view.
pub struct KnowledgeColumns {
    pub side: El,
    pub document: El,
    pub access: Option<El>,
    pub actions: Vec<El>,
}

fn column(t: &Tokens, key: &str, words: W, l: Locale) -> El {
    col()
        .key(key.to_owned())
        .role("region")
        .label(words.text(l))
        .h_full()
        .min_w(t.layout.space.none)
        .min_h(t.layout.space.none)
        .scroll(ScrollSpec::default())
}

pub fn knowledge_page(
    t: &Tokens,
    columns: KnowledgeColumns,
    (place, size): (Place, SizeClass),
    l: Locale,
) -> El {
    let s = &t.layout.space;
    let page = Page::new(KNOWLEDGE_PAGE_KEY, W::PageTitle.text(l))
        .description(W::PageDescription.text(l))
        .place(place)
        .size_class(size)
        .locale(l);
    let page = columns.actions.into_iter().fold(page, Page::action);
    if is_tight(place, size) {
        return page
            .child(
                col()
                    .key("knowledge-columns")
                    .w_full()
                    .gap(s.md)
                    .child(columns.side)
                    .child(columns.document)
                    .children(columns.access),
            )
            .build(t);
    }
    let edge = hairline(t);
    let rule = t.kit.c.border_muted;
    let side = column(t, "knowledge-side-column", W::Tree, l)
        .w(LIST_WIDTH)
        .pr(s.md)
        .border_sides([s.none, edge, s.none, s.none], rule)
        .child(columns.side);
    let document = column(t, "knowledge-document-column", W::DocumentColumn, l)
        .grow(1.0)
        .px(s.lg)
        .child(columns.document);
    let access = columns.access.map(|panel| {
        column(t, "knowledge-access-column", W::Access, l)
            .w(ACCESS_WIDTH)
            .pl(s.md)
            .border_sides([s.none, s.none, s.none, edge], rule)
            .child(panel)
    });
    page.scrolls(false)
        .child(
            row()
                .key("knowledge-columns")
                .w_full()
                .h_full()
                .child(side)
                .child(document)
                .children(access),
        )
        .build(t)
}
