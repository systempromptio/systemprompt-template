//! A raised container on the one surface: a title with an optional icon, a
//! label, an optional figure, actions and any body.
//!
//! The figure is the card's headline, set largest in tabular digits, never
//! above the theme's title step; the title names the card and the label says
//! what the figure counts.

use crate::feedback::Tone;
use crate::layout::hairline;
use crate::surface::{Elevation, Notch};
use crate::theme::Tokens;
use crate::theme::rune::{El, Icon, TextStyle, col, el, icon, row, text};

// Why: OpenType tabular figures, so a changing count keeps its width.
const TABULAR: &str = "'tnum' 1";

/// A raised group with an accessible name from its title.
#[expect(
    missing_debug_implementations,
    reason = "Rune elements and callbacks have no Debug"
)]
pub struct Card {
    key: String,
    title: Option<(String, Option<&'static Icon>)>,
    description: Option<String>,
    figure: Option<String>,
    tone: Option<Tone>,
    actions: Vec<El>,
    children: Vec<El>,
}

impl Card {
    pub fn new(key: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            title: None,
            description: None,
            figure: None,
            tone: None,
            actions: Vec::new(),
            children: Vec::new(),
        }
    }

    #[must_use]
    pub fn title(mut self, title: impl Into<String>, glyph: Option<&'static Icon>) -> Self {
        self.title = Some((title.into(), glyph));
        self
    }

    #[must_use]
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    // Why: the one number the card exists to show, already formatted.
    #[must_use]
    pub fn figure(mut self, figure: impl Into<String>) -> Self {
        self.figure = Some(figure.into());
        self
    }

    #[must_use]
    pub const fn tone(mut self, tone: Tone) -> Self {
        self.tone = Some(tone);
        self
    }

    #[must_use]
    pub fn action(mut self, action: El) -> Self {
        self.actions.push(action);
        self
    }

    #[must_use]
    pub fn child(mut self, child: El) -> Self {
        self.children.push(child);
        self
    }

    pub fn build(self, t: &Tokens) -> El {
        let k = &t.kit;
        let s = &t.layout.space;
        let mut card = col()
            .key(self.key)
            .role("group")
            .padding(s.md)
            .gap(s.xs)
            .fill(fill(t));
        if let Some(tone) = self.tone {
            card = card.child(rule(t, tone));
        }
        if let Some((title, glyph)) = self.title {
            card = card.label(title.clone());
            let mut head = row().key("head").gap(s.xs).center_y();
            if let Some(glyph) = glyph {
                head = head.child(icon(glyph, t.icons.md).color(k.c.icon_muted).a11y_hidden());
            }
            card = card.child(
                head.child(
                    text(title)
                        .key("title")
                        .font(k.ty.ui_medium)
                        .color(k.c.text_base)
                        .a11y_hidden(),
                ),
            );
        }
        if let Some(description) = self.description {
            card = card.child(
                text(description)
                    .key("description")
                    .font(k.ty.small)
                    .color(k.c.text_muted),
            );
        }
        if let Some(figure) = self.figure {
            let font = TextStyle {
                features: TABULAR,
                ..t.headings.title
            };
            card = card.child(text(figure).key("figure").font(font).color(k.c.text_base));
        }
        card = card.children(self.children);
        if !self.actions.is_empty() {
            card = card.child(
                row()
                    .key("actions")
                    .pt(s.xs)
                    .gap(s.xs)
                    .children(self.actions),
            );
        }
        crate::surface::shape(t, card, Elevation::Raised, Notch::Medium)
    }
}

// Why: A tone marks the card with a rule down its leading edge, inside the
// padding, in the tone's decorative colour (the brand orange for the
// accent), never a text colour.
fn rule(t: &Tokens, tone: Tone) -> El {
    let colour = match tone {
        Tone::Accent => t.kit.c.icon_accent,
        other => other.colors(t).solid,
    };
    let s = &t.layout.space;
    el().key("accent-rule")
        .pin(Some(s.none), Some(s.md), None, Some(s.md))
        .w(hairline(t))
        .radius(t.layout.radius_full)
        .fill(colour)
        .a11y_hidden()
}

// Why: on the window's material a card is a subtle tint with its hairline,
// the glass reading through (Fluent's settings card on Mica), never an
// opaque white box; on an opaque ground it is the raised surface.
fn fill(t: &Tokens) -> crate::theme::rune::Color {
    if crate::environment::get().material {
        crate::button::control_fill(t)
    } else {
        crate::surface::fill(t, Elevation::Raised)
    }
}
