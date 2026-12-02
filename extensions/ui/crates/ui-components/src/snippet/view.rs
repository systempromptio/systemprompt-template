//! A snippet drawn: a cut of running text with each match of the query
//! highlighted in place, in the selection tint at the strong weight, and an
//! ellipsis where text was cut before or after it. A reader hears the
//! snippet's words whole. With no text it says there is no preview.

use super::strings::SnippetWords;
use super::{cut, runs};
use crate::locale::{Catalogue, Locale};
use crate::size_class::SizeClass;
use crate::theme::Tokens;
use crate::theme::rune::{El, Span, rich};
use crate::typography::{TextRole, caption};

// Why: the cut marks, typography rather than words, the same in every
// language.
const ELLIPSIS: &str = "\u{2026}";

/// A cut of a document's text around what was searched for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Snippet {
    key: String,
    text: String,
    query: String,
    length: Option<usize>,
    locale: Locale,
    class: SizeClass,
}

impl Snippet {
    pub fn new(key: impl Into<String>, text: impl Into<String>, query: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            text: text.into(),
            query: query.into(),
            length: None,
            locale: Locale::En,
            class: SizeClass::Regular,
        }
    }

    // Why: the most characters shown; without it the whole text shows.
    #[must_use]
    pub const fn length(mut self, length: usize) -> Self {
        self.length = Some(length);
        self
    }

    #[must_use]
    pub const fn locale(mut self, locale: Locale) -> Self {
        self.locale = locale;
        self
    }

    #[must_use]
    pub const fn size_class(mut self, class: SizeClass) -> Self {
        self.class = class;
        self
    }

    pub fn build(self, t: &Tokens) -> El {
        if self.text.trim().is_empty() {
            return caption(t, self.class, SnippetWords::Empty.text(self.locale)).key(self.key);
        }
        let part = match self.length {
            Some(length) => cut(&self.text, &self.query, length),
            None => super::Cut {
                text: self.text.clone(),
                before: false,
                after: false,
            },
        };
        let mut content = String::new();
        if part.before {
            content.push_str(ELLIPSIS);
        }
        let mut spans = Vec::new();
        let strong = t.headings.title.weight;
        for run in runs(&part.text, &self.query) {
            let start = content.len();
            content.push_str(&run.text);
            if run.hit {
                spans.push(Span {
                    bg: Some(t.colors.selection),
                    ..Span::new(start, content.len()).weight(strong)
                });
            }
        }
        if part.after {
            content.push_str(ELLIPSIS);
        }
        let font = TextRole::Body.style(t, self.class);
        rich(content.clone(), spans)
            .key(self.key)
            .font(font)
            .color(TextRole::Body.ink(t))
            .wrap()
            .role("text")
            .label(content)
    }
}
