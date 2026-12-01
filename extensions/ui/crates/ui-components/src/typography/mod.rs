//! One type scale by role. A view names what a piece of text is (a page
//! title, a row's meta line) and never a size: each role takes its size,
//! weight, family and ink from the theme's type tokens. Headings and titles
//! are in the display family at the semibold weight, body copy in the UI
//! family, code and ids in the system mono, and figures in the display family
//! with tabular digits, and the wordmark beside the brand mark, the one text
//! in the brand face. The scale is Fluent's ramp: Caption 12, Body 14, Body
//! Strong 14 semibold, Subtitle 20 for a page title (a page's, a dialog's
//! and a sign-in step's alike), and nothing larger inside the app; the
//! splash's pitch is the one display line, outside it; figures (costs, tokens,
//! times) take tabular digits.

use crate::size_class::SizeClass;
use crate::theme::Tokens;
use crate::theme::rune::{Color, El, TextStyle, text};

/// What a piece of text is, from the largest role to the smallest.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TextRole {
    Figure,
    PageTitle,
    SectionTitle,
    ItemTitle,
    Body,
    BodyStrong,
    Meta,
    Caption,
    Mono,
    Wordmark,
    Pitch,
}

impl TextRole {
    pub const ALL: [Self; 11] = [
        Self::Figure,
        Self::PageTitle,
        Self::SectionTitle,
        Self::ItemTitle,
        Self::Body,
        Self::BodyStrong,
        Self::Meta,
        Self::Caption,
        Self::Mono,
        Self::Wordmark,
        Self::Pitch,
    ];

    // Why: The role's style at a size class. No role is set under the
    // floor: a theme whose caption step is smaller than the floor is raised
    // to it, and a phone's floor is one point higher than a desktop's.
    #[must_use]
    pub fn style(self, t: &Tokens, size: SizeClass) -> TextStyle {
        let ty = &t.kit.ty;
        let h = &t.headings;
        let strong = h.title.weight;
        let display = h.title.family;
        let style = match self {
            Self::Figure => h.title.features(TABULAR),
            // Why: Fluent's ramp: a page title is Subtitle (20 semibold),
            // a section or item title Body Strong (14 semibold), secondary
            // text Caption (12); nothing larger inside the app (N9).
            Self::PageTitle => h.title,
            Self::SectionTitle => weighted(ty.ui, strong).family(display),
            Self::ItemTitle => weighted(ty.ui, strong).family(display),
            Self::Body => ty.ui,
            Self::BodyStrong => weighted(ty.ui, strong),
            Self::Meta => ty.text_xsmall,
            Self::Caption => ty.text_xsmall,
            Self::Mono => ty.mono,
            Self::Wordmark => h.wordmark,
            // Why: the one line larger than a page title, the signed-out
            // splash's head on its brand panel, outside the app (N9).
            Self::Pitch => h.display,
        };
        lift(style, floor(size))
    }

    #[must_use]
    pub const fn ink(self, t: &Tokens) -> Color {
        let c = &t.kit.c;
        match self {
            Self::Meta | Self::Caption => c.text_muted,
            _ => c.text_base,
        }
    }

    // Why: a title is a heading to a reader; the rest is plain text.
    #[must_use]
    pub const fn is_heading(self) -> bool {
        matches!(self, Self::PageTitle | Self::SectionTitle)
    }
}

// Why: digits of one width, so a figure that counts up does not jitter.
const TABULAR: &str = "'tnum' 1";

// Why: the smallest text the product sets, in points: 12 on a desktop and
// 13 on a phone held at arm's length.
const FLOOR_REGULAR: f32 = 12.0;
const FLOOR_COMPACT: f32 = 13.0;

#[must_use]
pub const fn floor(size: SizeClass) -> f32 {
    match size {
        SizeClass::Compact => FLOOR_COMPACT,
        SizeClass::Regular | SizeClass::Wide => FLOOR_REGULAR,
    }
}

const fn weighted(style: TextStyle, weight: f32) -> TextStyle {
    TextStyle { weight, ..style }
}

// Why: a style raised to `min` keeps its leading in proportion, so a lifted
// caption does not collide with the line below it.
fn lift(style: TextStyle, min: f32) -> TextStyle {
    if style.size >= min {
        return style;
    }
    let line = if style.line_height > 0.0 {
        style.line_height * min / style.size
    } else {
        0.0
    };
    TextStyle {
        size: min,
        line_height: line,
        ..style
    }
}

// Why: Text in a role, in the role's ink; headings are marked for readers.
#[must_use]
pub fn role(t: &Tokens, size: SizeClass, which: TextRole, copy: impl Into<String>) -> El {
    let el = text(copy.into())
        .font(which.style(t, size))
        .color(which.ink(t));
    if which.is_heading() {
        el.role("heading")
    } else {
        el
    }
}

#[must_use]
pub fn page_title(t: &Tokens, size: SizeClass, copy: impl Into<String>) -> El {
    role(t, size, TextRole::PageTitle, copy)
}

#[must_use]
pub fn section_title(t: &Tokens, size: SizeClass, copy: impl Into<String>) -> El {
    role(t, size, TextRole::SectionTitle, copy)
}

#[must_use]
pub fn item_title(t: &Tokens, size: SizeClass, copy: impl Into<String>) -> El {
    role(t, size, TextRole::ItemTitle, copy)
}

#[must_use]
pub fn body(t: &Tokens, size: SizeClass, copy: impl Into<String>) -> El {
    role(t, size, TextRole::Body, copy)
}

#[must_use]
pub fn body_strong(t: &Tokens, size: SizeClass, copy: impl Into<String>) -> El {
    role(t, size, TextRole::BodyStrong, copy)
}

#[must_use]
pub fn meta(t: &Tokens, size: SizeClass, copy: impl Into<String>) -> El {
    role(t, size, TextRole::Meta, copy)
}

#[must_use]
pub fn caption(t: &Tokens, size: SizeClass, copy: impl Into<String>) -> El {
    role(t, size, TextRole::Caption, copy)
}

#[must_use]
pub fn mono(t: &Tokens, size: SizeClass, copy: impl Into<String>) -> El {
    role(t, size, TextRole::Mono, copy)
}

#[must_use]
pub fn figure(t: &Tokens, size: SizeClass, copy: impl Into<String>) -> El {
    role(t, size, TextRole::Figure, copy)
}

// Why: the head of the signed-out splash's brand panel, the only text set
// above a page title; a view names the role and never reads a heading
// style itself.
#[must_use]
pub fn pitch(t: &Tokens, size: SizeClass, copy: impl Into<String>) -> El {
    role(t, size, TextRole::Pitch, copy)
}

// Why: the product name beside the brand mark; decision 18 keeps the brand
// face for it alone.
#[must_use]
pub fn wordmark(t: &Tokens, size: SizeClass, copy: impl Into<String>) -> El {
    role(t, size, TextRole::Wordmark, copy)
}
