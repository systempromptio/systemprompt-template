//! Markdown on rune-kit's markdown widget, styled from ui-theme:
//!
//! headings one or two steps over the body in the display family's weight,
//! never a page headline inside a reply, body copy at the relaxed leading, code
//! fences in the syntax colours, diff fences in the diff colours.
//!
//! Links are Tab stops and open through Rune's open-url.

use crate::code::syntax_theme;
use crate::theme::Tokens;
use crate::theme::rune::{El, TextStyle};
use crate::theme::rune_kit::{Markdown as KitMarkdown, MarkdownStyle};

/// What a markdown block shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Markdown {
    key: String,
    source: String,
    label: Option<String>,
    streaming: bool,
    selectable: bool,
}

impl Markdown {
    pub fn new(key: impl Into<String>, source: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            source: source.into(),
            label: None,
            streaming: false,
            selectable: false,
        }
    }

    #[must_use]
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    #[must_use]
    pub const fn streaming(mut self, streaming: bool) -> Self {
        self.streaming = streaming;
        self
    }

    #[must_use]
    pub const fn selectable(mut self, selectable: bool) -> Self {
        self.selectable = selectable;
        self
    }

    pub fn style(t: &Tokens) -> MarkdownStyle {
        let d = &t.diff;
        MarkdownStyle::from_kit(&t.kit)
            .syntax_theme(syntax_theme(t))
            .diff(d.added_bg, d.removed_bg)
            .diff_text(d.added_fg, d.removed_fg)
            .diff_hunk(d.hunk_bg)
            .heading_font(1, t.headings.title)
            .heading_font(2, heading(t.kit.ty.body, t))
            .heading_font(3, heading(t.kit.ty.ui, t))
            .body_font(t.headings.prose)
    }

    // Why: a link opens in the system browser; when that fails the caller
    // gets the address so it can say so.
    pub fn view<S: 'static>(
        &self,
        t: &Tokens,
        on_link_failed: impl Fn(&mut S, &str) + 'static,
    ) -> El {
        let el = KitMarkdown::new(self.source.clone())
            .style(Self::style(t))
            .streaming(self.streaming)
            .selectable(self.selectable)
            .on_link_tx(move |state: &mut S, url, tx| {
                if tx.open_url(url).is_err() {
                    on_link_failed(state, url);
                }
            })
            .build(&t.kit)
            .key(self.key.clone());
        match &self.label {
            Some(label) => el.label(label.clone()),
            None => el,
        }
    }
}

// Why: a lower heading is a UI step at the title's weight and family, so a
// reply's sections read as structure rather than as page headlines.
const fn heading(step: TextStyle, t: &Tokens) -> TextStyle {
    TextStyle {
        weight: t.headings.title.weight,
        family: t.headings.title.family,
        ..step
    }
}
