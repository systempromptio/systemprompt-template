//! The states a page shows besides its content, one way on every page:
//! loading as skeleton rows in the content's own geometry, empty as a
//! glyph, a title and one line with an optional action, a read that failed
//! with its retry, and a refusal by policy with the way to ask.

use super::strings::PageWords;
use crate::empty_state::EmptyState;
use crate::locale::{Catalogue, Locale};
use crate::notice::{Callout, CalloutTone};
use crate::size_class::SizeClass;
use crate::skeleton::{RowKind, skeleton_list};
use crate::theme::Tokens;
use crate::theme::rune::{El, Icon, LiveRegion, col, icon, row};
use crate::typography;

#[must_use]
pub fn loading(t: &Tokens, key: &str, (kind, count): (RowKind, usize), locale: Locale) -> El {
    skeleton_list(
        t,
        key.to_owned(),
        PageWords::Loading.text(locale),
        kind,
        count,
    )
}

crate::opaque_debug!(Empty);

/// An empty page or list: what is missing and how to fill it.
pub struct Empty {
    key: String,
    glyph: Option<&'static Icon>,
    title: String,
    line: String,
    action: Option<El>,
}

impl Empty {
    pub fn new(key: impl Into<String>, title: impl Into<String>, line: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            glyph: None,
            title: title.into(),
            line: line.into(),
            action: None,
        }
    }

    #[must_use]
    pub const fn glyph(mut self, glyph: &'static Icon) -> Self {
        self.glyph = Some(glyph);
        self
    }

    #[must_use]
    pub fn action(mut self, action: El) -> Self {
        self.action = Some(action);
        self
    }

    pub fn build(self, t: &Tokens, size: SizeClass) -> El {
        let s = &t.layout.space;
        let key = self.key;
        let glyph = self.glyph.map(|g| {
            row().key(format!("{key}-glyph-row")).px(s.md).child(
                icon(g, t.icons.lg)
                    .key(format!("{key}-glyph"))
                    .color(t.kit.c.icon_muted)
                    .a11y_hidden(),
            )
        });
        col()
            .key(key.clone())
            .role("status")
            .label(self.title.clone())
            .w_full()
            .py(s.xl)
            .gap(s.xs)
            .items_start()
            .children(glyph)
            .child(
                typography::item_title(t, size, self.title)
                    .key(format!("{key}-title"))
                    .px(s.md)
                    .wrap(),
            )
            .child(EmptyState::new(format!("{key}-line"), self.line).build(t))
            .children(self.action.map(|a| {
                row()
                    .key(format!("{key}-action"))
                    .px(s.md)
                    .pt(s.xs)
                    .child(a)
            }))
    }
}

// Why: the callout's own action has no key; a page's retry and ask carry
// keys the host and the tests address, so it is appended as the one control.
fn with_action(callout: El, action: El) -> El {
    callout.child(row().key("callout-action").child(action))
}

#[must_use]
pub fn failed(
    t: &Tokens,
    (key, title, cause): (&str, &str, &str),
    size: SizeClass,
    retry: El,
    locale: Locale,
) -> El {
    let callout = Callout::new(key.to_owned(), CalloutTone::Warning, title, cause)
        .next_step(PageWords::FailedNext.text(locale))
        .size_class(size)
        .build(t)
        .live_region(LiveRegion::Assertive);
    with_action(callout, retry)
}

#[must_use]
pub fn refused(
    t: &Tokens,
    (key, cause): (&str, &str),
    size: SizeClass,
    ask: Option<El>,
    locale: Locale,
) -> El {
    let callout = Callout::new(
        key.to_owned(),
        CalloutTone::Warning,
        PageWords::Refused.text(locale),
        cause,
    )
    .next_step(PageWords::RefusedNext.text(locale))
    .size_class(size)
    .build(t)
    .live_region(LiveRegion::Polite);
    match ask {
        Some(ask) => with_action(callout, ask),
        None => callout,
    }
}
