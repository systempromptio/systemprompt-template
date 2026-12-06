//! The conversation's own text size: its saved form in the window file, and
//! the tokens the transcript and the composer draw with, the theme's type
//! roles moved up its own scale while the rest of the window keeps them.

use std::sync::{Mutex, PoisonError};

use serde::{Deserialize, Deserializer, Serialize, Serializer};
use systemprompt_ui_views::components::theme::Tokens;
use systemprompt_ui_views::components::theme::rune::TextStyle;
use systemprompt_ui_views::settings::ChatSize;

use super::super::LiveApp;

// Why: the conversation's text size as the window file writes it: `large`,
// `xlarge` or no key at all for normal; a value this build does not know
// reads as normal.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SavedChatSize(pub ChatSize);

impl Serialize for SavedChatSize {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        self.0.choice().serialize(s)
    }
}

impl<'de> Deserialize<'de> for SavedChatSize {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let stored = Option::<serde_json::Value>::deserialize(d)?;
        Ok(Self(ChatSize::size(
            stored.as_ref().and_then(|v| v.as_str()),
        )))
    }
}

// Why: a role moved up the theme's own type scale by `rungs`: it takes the
// size of the rung that many above its own, and its leading in proportion.
fn step(style: &mut TextStyle, scale: &[f32], rungs: usize) {
    let Some(last) = scale.len().checked_sub(1) else {
        return;
    };
    let own = scale.iter().position(|s| *s >= style.size).unwrap_or(last);
    let size = scale[(own + rungs).min(last)];
    if style.size > 0.0 && style.line_height > 0.0 {
        style.line_height *= size / style.size;
    }
    style.size = size;
}

// Why: the tokens the conversation draws with; every other part of the
// window keeps the theme's.
#[must_use]
pub fn chat_scaled(t: &Tokens, size: ChatSize) -> Tokens {
    let mut out = t.clone();
    let rungs = size.rungs();
    if rungs == 0 {
        return out;
    }
    let (ty, h) = (&t.kit.ty, &t.headings);
    let scale = [
        ty.text_xsmall.size,
        ty.text_small.size,
        ty.ui.size,
        ty.body.size,
        h.title.size,
        h.heading.size,
        h.display.size,
    ];
    let ty = &mut out.kit.ty;
    for style in [
        &mut ty.ui,
        &mut ty.ui_medium,
        &mut ty.ui_compact,
        &mut ty.small,
        &mut ty.small_medium,
        &mut ty.body,
        &mut ty.body_medium,
        &mut ty.text_small,
        &mut ty.text_small_medium,
        &mut ty.text_xsmall,
        &mut ty.text_xsmall_medium,
        &mut ty.mono,
        &mut out.headings.prose,
        &mut out.headings.title,
        &mut out.headings.heading,
    ] {
        step(style, &scale, rungs);
    }
    out
}

/// The window's scaled copies of the theme's tokens, one per scheme and size.
// Why: views take `&'static Tokens`; one scaled copy per scheme and size is
// made once and kept for the window's life, so a frame never builds tokens.
#[derive(Default)]
pub struct ChatTokens(Mutex<Vec<(usize, ChatSize, &'static Tokens)>>);

impl std::fmt::Debug for ChatTokens {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ChatTokens").finish_non_exhaustive()
    }
}

impl LiveApp {
    // Why: the transcript and the composer draw with these; Normal is the
    // theme's own tokens.
    #[must_use]
    pub fn chat_tokens(&self, t: &'static Tokens) -> &'static Tokens {
        let size = self.settings.chat_size;
        if size == ChatSize::Normal {
            return t;
        }
        let base = std::ptr::from_ref(t).addr();
        let mut kept = self
            .chat_tokens
            .0
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        if let Some((_, _, scaled)) = kept.iter().find(|(b, s, _)| *b == base && *s == size) {
            return scaled;
        }
        let scaled: &'static Tokens = Box::leak(Box::new(chat_scaled(t, size)));
        kept.push((base, size, scaled));
        scaled
    }
}
