//! A raised container: a title with an optional icon, a description, actions
//! and any body, on rune-kit's card.

use crate::feedback::Tone;
use crate::surface::{Elevation, Notch};
use crate::theme::Tokens;
use crate::theme::rune::{El, Icon};
use crate::theme::rune_kit::Card as KitCard;

/// A raised group with an accessible name from its title.
pub struct Card {
    key: String,
    title: Option<(String, Option<&'static Icon>)>,
    description: Option<String>,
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
        let mut card = KitCard::new();
        if let Some(tone) = self.tone {
            card = card.accent(tone.colors(t).solid);
        }
        if let Some((title, glyph)) = self.title {
            card = card.title(title, glyph);
        }
        if let Some(description) = self.description {
            card = card.description(description);
        }
        for action in self.actions {
            card = card.action(action);
        }
        for child in self.children {
            card = card.child(child);
        }
        crate::surface::shape(
            t,
            card.build(k).key(self.key).fill(k.c.surface_raised),
            Elevation::Raised,
            Notch::Medium,
        )
    }
}
