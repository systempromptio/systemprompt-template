//! The callout: a bordered block for a blocking failure or a refusal.

use super::{Action, action};
use crate::button::ButtonKind;
use crate::feedback::Tone;
use crate::size_class::SizeClass;
use crate::theme::Tokens;
use crate::theme::rune::{El, col, row};
use crate::typography::{TextRole, role};

/// How serious a callout is. There is no neutral or success callout: those
/// are not blocking.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CalloutTone {
    Danger,
    Warning,
    Info,
}

impl CalloutTone {
    const fn tone(self) -> Tone {
        match self {
            Self::Danger => Tone::Danger,
            Self::Warning => Tone::Warning,
            Self::Info => Tone::Info,
        }
    }
}

/// A title, the cause, the next step and one action, in a toned box.
#[expect(
    missing_debug_implementations,
    reason = "Rune elements and callbacks have no Debug"
)]
pub struct Callout {
    key: String,
    tone: CalloutTone,
    title: String,
    cause: String,
    next: Option<String>,
    class: SizeClass,
    action: Option<Action>,
}

impl Callout {
    pub fn new(
        key: impl Into<String>,
        tone: CalloutTone,
        title: impl Into<String>,
        cause: impl Into<String>,
    ) -> Self {
        Self {
            key: key.into(),
            tone,
            title: title.into(),
            cause: cause.into(),
            next: None,
            class: SizeClass::Regular,
            action: None,
        }
    }

    // Why: what the user can do now, in the caller's words.
    #[must_use]
    pub fn next_step(mut self, next: impl Into<String>) -> Self {
        self.next = Some(next.into());
        self
    }

    #[must_use]
    pub const fn size_class(mut self, class: SizeClass) -> Self {
        self.class = class;
        self
    }

    #[must_use]
    pub fn action<S: 'static>(
        mut self,
        label: impl Into<String>,
        f: impl Fn(&mut S) + 'static,
    ) -> Self {
        self.action = Some(action(ButtonKind::Secondary, label.into(), f));
        self
    }

    pub fn build(self, t: &Tokens) -> El {
        let s = &t.layout.space;
        let tone = self.tone.tone();
        let c = tone.colors(t);
        let mut description = self.cause.clone();
        if let Some(next) = &self.next {
            description = format!("{description} {next}");
        }
        let mut block = col()
            .key(self.key)
            .role(tone.role())
            .label(self.title.clone())
            .description(description)
            .w_full()
            .padding(s.md)
            .gap(s.xs)
            .fill(c.bg)
            .corners(crate::surface::corners(t, crate::surface::Notch::Small))
            .border(crate::layout::edge(t), c.border)
            .child(
                role(t, self.class, TextRole::BodyStrong, self.title)
                    .key("title")
                    .a11y_hidden(),
            )
            .child(
                role(t, self.class, TextRole::Body, self.cause)
                    .key("cause")
                    .wrap()
                    .w_full()
                    .a11y_hidden(),
            );
        if let Some(next) = self.next {
            block = block.child(
                role(t, self.class, TextRole::Meta, next)
                    .key("next")
                    .wrap()
                    .w_full()
                    .a11y_hidden(),
            );
        }
        // Why: in a row the action keeps its own width rather than the
        // column's.
        if let Some(action) = self.action {
            block = block.child(row().child(action(t)));
        }
        block
    }
}
