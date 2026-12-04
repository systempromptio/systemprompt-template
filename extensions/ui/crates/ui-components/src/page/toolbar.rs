//! The row under a page's header that narrows or switches what the body
//! shows: a search field, filter chips, a segmented switch, and the
//! page's actions on the body at the trailing edge. Every slot is optional.
//! The bar is one line, a bar's height tall: the chips sit on a strip of
//! their own under it and wrap there, so the search field keeps the least
//! width its caller gave it and nothing runs past the row's edge.

use super::strings::PageWords;
use crate::locale::{Catalogue, Locale};
use crate::size_class::SizeClass;
use crate::theme::Tokens;
use crate::theme::rune::{El, col, row};

// Why: a search field reads a query of a few words at the body size and
// stops there, leaving the row to the chips and actions.
pub const SEARCH_WIDTH: f32 = 320.0;

crate::opaque_debug!(Toolbar);

/// A toolbar's slots, each filled by the caller's own control.
pub struct Toolbar {
    key: String,
    search: Option<El>,
    search_min: Option<f32>,
    filters: Vec<El>,
    segmented: Option<El>,
    actions: Vec<El>,
    size: SizeClass,
    locale: Locale,
}

impl Toolbar {
    pub fn new(key: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            search: None,
            search_min: None,
            filters: Vec::new(),
            segmented: None,
            actions: Vec::new(),
            size: SizeClass::Regular,
            locale: Locale::En,
        }
    }

    #[must_use]
    pub fn search(mut self, field: El) -> Self {
        self.search = Some(field);
        self
    }

    // Why: the narrowest the search slot may get; without it the slot
    // keeps the least width its field asks for.
    #[must_use]
    pub const fn search_min_width(mut self, width: f32) -> Self {
        self.search_min = Some(width);
        self
    }

    #[must_use]
    pub fn filter(mut self, chip: El) -> Self {
        self.filters.push(chip);
        self
    }

    #[must_use]
    pub fn segmented(mut self, control: El) -> Self {
        self.segmented = Some(control);
        self
    }

    #[must_use]
    pub fn action(mut self, action: El) -> Self {
        self.actions.push(action);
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
        let compact = self.size.is_compact();
        let search_min = self.search_min;
        let search = self.search.map(|field| {
            let slot = col().key(format!("{key}-search")).grow(1.0);
            let slot = match search_min {
                Some(least) => slot.min_w(least),
                None => slot,
            };
            if compact {
                slot.w_full().child(field)
            } else {
                slot.max_w(SEARCH_WIDTH).child(field)
            }
        });
        let filters = (!self.filters.is_empty()).then(|| {
            row()
                .key(format!("{key}-filters"))
                .w_full()
                .gaps(s.xs, s.xs)
                .center_y()
                .min_w(s.none)
                .flex_wrap()
                .children(self.filters)
        });
        let actions = (!self.actions.is_empty()).then(|| {
            row()
                .key(format!("{key}-trailing"))
                .gap(s.xs)
                .center_y()
                .children(self.actions)
        });
        let bar = row()
            .key(key.clone())
            .role("toolbar")
            .label(PageWords::Toolbar.text(self.locale))
            .w_full()
            .h(self.size.bar_height(t))
            .gap(s.sm)
            .center_y()
            .children(search)
            .children(self.segmented)
            .child(col().key(format!("{key}-spacer")).grow(1.0))
            .children(actions);
        col()
            .key(format!("{key}-strip"))
            .w_full()
            .gap(s.xs)
            .child(bar)
            .children(filters)
    }
}
