//! The one page scaffold every destination lays itself out in.
//!
//! A header (the page's title, one line on what it holds, trailing actions), an
//! optional toolbar, then a body of section cards, a list, or a list beside
//! its detail.
//!
//! The page owns its scroll, anchors to the leading edge behind
//! a gutter and grows with the window up to one page measure; a form keeps
//! the narrower reading measure. In a pane, or at the compact size, the
//! title drops to the section step and the gutter tightens. Content sits on
//! the opaque app surface.

mod header;
mod list_detail;
mod section;
mod states;
pub mod strings;
mod toolbar;

pub use list_detail::{LIST_WIDTH, ListDetail};
pub use section::{divided, fact_row, form_row, section_card};
pub use states::{Empty, failed, loading, refused};
pub use toolbar::{SEARCH_WIDTH, Toolbar};

use crate::locale::Locale;
use crate::size_class::SizeClass;
use crate::theme::Tokens;
use crate::theme::rune::{El, ScrollSpec, col, row};

#[must_use]
pub fn ground(t: &Tokens, el: El) -> El {
    el.fill(t.kit.c.page)
}

// Why: a page grows with the window to about the width a dashboard or list
// still reads at; a form keeps a prose measure inside it. One pair, here,
// until the theme carries a layout slot for them.
pub const PAGE_MAX: f32 = 1200.0;
pub const FORM_MEASURE: f32 = 760.0;

/// Where the page is hosted: the window's centre, or a side pane.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Place {
    #[default]
    Centre,
    Pane,
}

/// How wide the page's column may grow.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Measure {
    #[default]
    Page,
    Form,
}

impl Measure {
    #[must_use]
    pub const fn width(self) -> f32 {
        match self {
            Self::Page => PAGE_MAX,
            Self::Form => FORM_MEASURE,
        }
    }
}

// Why: the big title and the wide gutter belong to a page given the
// window's centre at a desktop size; a pane or a phone takes the tight one.
#[must_use]
pub const fn is_tight(place: Place, size: SizeClass) -> bool {
    matches!(place, Place::Pane) || size.is_compact()
}

#[must_use]
pub const fn gutter(t: &Tokens, place: Place, size: SizeClass) -> f32 {
    if is_tight(place, size) {
        t.layout.space.md
    } else {
        t.layout.space.xl
    }
}

#[must_use]
pub const fn rhythm(t: &Tokens, place: Place, size: SizeClass) -> f32 {
    if is_tight(place, size) {
        t.layout.space.md
    } else {
        t.layout.space.lg
    }
}

crate::opaque_debug!(Page);

/// A page: built once per frame from what the view holds.
// Why: lint-ok: core-duplicate the kit's page layout widget, not a live or loopback page
pub struct Page {
    key: String,
    title: String,
    description: Option<String>,
    actions: Vec<El>,
    back: Option<El>,
    toolbar: Option<El>,
    body: Vec<El>,
    place: Place,
    size: SizeClass,
    measure: Measure,
    scrolls: bool,
    focusable_title: bool,
    locale: Locale,
}

impl Page {
    pub fn new(key: impl Into<String>, title: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            title: title.into(),
            description: None,
            actions: Vec::new(),
            back: None,
            toolbar: None,
            body: Vec::new(),
            place: Place::Centre,
            size: SizeClass::Regular,
            measure: Measure::Page,
            scrolls: true,
            focusable_title: false,
            locale: Locale::En,
        }
    }

    #[must_use]
    pub fn description(mut self, line: impl Into<String>) -> Self {
        self.description = Some(line.into());
        self
    }

    #[must_use]
    pub fn action(mut self, action: El) -> Self {
        self.actions.push(action);
        self
    }

    // Why: a way back (a back link, a breadcrumb) on the title's leading
    // edge, above it, for a page opened from another.
    #[must_use]
    pub fn back(mut self, back: El) -> Self {
        self.back = Some(back);
        self
    }

    #[must_use]
    pub fn toolbar(mut self, toolbar: El) -> Self {
        self.toolbar = Some(toolbar);
        self
    }

    #[must_use]
    pub fn child(mut self, child: El) -> Self {
        self.body.push(child);
        self
    }

    #[must_use]
    pub fn children(mut self, children: impl IntoIterator<Item = El>) -> Self {
        self.body.extend(children);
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
    pub const fn measure(mut self, measure: Measure) -> Self {
        self.measure = measure;
        self
    }

    // Why: a body that scrolls itself (a list beside its detail) asks the
    // page not to, so there is one scroll per region and the column fills
    // the height instead.
    #[must_use]
    pub const fn scrolls(mut self, scrolls: bool) -> Self {
        self.scrolls = scrolls;
        self
    }

    // Why: a page opened by a press moves focus to its heading.
    #[must_use]
    pub const fn focusable_title(mut self, focusable: bool) -> Self {
        self.focusable_title = focusable;
        self
    }

    #[must_use]
    pub const fn locale(mut self, locale: Locale) -> Self {
        self.locale = locale;
        self
    }

    pub fn build(self, t: &Tokens) -> El {
        let (place, size) = (self.place, self.size);
        let edge = gutter(t, place, size);
        let head = header::PageHeader {
            key: &self.key,
            title: &self.title,
            description: self.description.as_deref(),
            place,
            size,
            focusable: self.focusable_title,
            locale: self.locale,
        }
        .build(t, self.actions);
        let mut column = col()
            .key(format!("{}-column", self.key))
            .w_full()
            .max_w(self.measure.width())
            .px(edge)
            .pt(edge)
            .pb(if self.scrolls {
                edge
            } else {
                t.layout.space.none
            })
            .gap(rhythm(t, place, size))
            .children(
                self.back
                    .map(|back| row().key(format!("{}-back", self.key)).w_full().child(back)),
            )
            .child(head)
            .children(self.toolbar);
        if self.scrolls {
            column = column.children(self.body);
        } else {
            column = column.h_full().child(
                col()
                    .key(format!("{}-body", self.key))
                    .w_full()
                    .grow(1.0)
                    .min_h(t.layout.space.none)
                    .children(self.body),
            );
        }
        let root = col()
            .key(self.key)
            .role(match place {
                Place::Centre => "main",
                Place::Pane => "region",
            })
            .label(self.title)
            .w_full()
            .h_full();
        let root = ground(t, root);
        if self.scrolls {
            root.scroll(ScrollSpec::default()).child(column)
        } else {
            root.child(column)
        }
    }
}
