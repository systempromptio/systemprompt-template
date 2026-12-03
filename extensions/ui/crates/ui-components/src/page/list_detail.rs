//! A list beside the detail of its selected row: the list at a fixed
//! readable width, the detail growing into the rest, a hairline between,
//! each scrolling on its own. In a pane or at the compact size it is one
//! column: the detail when one is open, else the list.

use super::strings::PageWords;
use super::{Place, is_tight};
use crate::layout::hairline;
use crate::locale::{Catalogue, Locale};
use crate::size_class::SizeClass;
use crate::theme::Tokens;
use crate::theme::rune::{El, ScrollSpec, col, row};

// Why: a list row's title, its meta and a trailing badge at the body size
// fit this width without truncating the common case.
pub const LIST_WIDTH: f32 = 320.0;

crate::opaque_debug!(ListDetail);

/// The two columns and which one a single column shows.
pub struct ListDetail {
    key: String,
    list: El,
    detail: Option<El>,
    list_width: f32,
    place: Place,
    size: SizeClass,
    locale: Locale,
}

impl ListDetail {
    pub fn new(key: impl Into<String>, list: El) -> Self {
        Self {
            key: key.into(),
            list,
            detail: None,
            list_width: LIST_WIDTH,
            place: Place::Centre,
            size: SizeClass::Regular,
            locale: Locale::En,
        }
    }

    // Why: the detail of the selected row; none shows the list alone in one
    // column and an empty detail beside it in two.
    #[must_use]
    pub fn detail(mut self, detail: Option<El>) -> Self {
        self.detail = detail;
        self
    }

    #[must_use]
    pub const fn list_width(mut self, width: f32) -> Self {
        self.list_width = width;
        self
    }

    #[must_use]
    pub const fn place(mut self, place: Place) -> Self {
        self.place = place;
        self
    }

    #[must_use]
    pub const fn size_class(mut self, size: SizeClass) -> Self {
        self.size = size;
        self
    }

    #[must_use]
    pub const fn locale(mut self, locale: Locale) -> Self {
        self.locale = locale;
        self
    }

    pub fn build(self, t: &Tokens) -> El {
        let s = &t.layout.space;
        let key = self.key;
        let l = self.locale;
        let region = |which: &str, words: PageWords| {
            col()
                .key(format!("{key}-{which}"))
                .role("region")
                .label(words.text(l))
                .h_full()
                .min_w(s.none)
                .scroll(ScrollSpec::default())
        };
        if is_tight(self.place, self.size) {
            let shown = match self.detail {
                Some(detail) => region("detail", PageWords::Detail).w_full().child(detail),
                None => region("list", PageWords::List).w_full().child(self.list),
            };
            return col().key(key.clone()).w_full().h_full().child(shown);
        }
        let list = region("list", PageWords::List)
            .w(self.list_width)
            .border_sides([s.none, hairline(t), s.none, s.none], t.kit.c.border_muted)
            .child(self.list);
        let detail = region("detail", PageWords::Detail)
            .grow(1.0)
            .children(self.detail);
        row()
            .key(key.clone())
            .w_full()
            .h_full()
            .child(list)
            .child(detail)
    }
}
