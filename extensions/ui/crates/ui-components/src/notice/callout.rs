//! The callout: a bordered block for a blocking failure or a refusal.

use super::{ACTION_KEY, Action, action};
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

crate::opaque_debug!(Callout);

/// A title, the cause, the next step and one action, in a toned box.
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
        self,
        label: impl Into<String>,
        f: impl Fn(&mut S) + 'static,
    ) -> Self {
        self.action_keyed(ACTION_KEY, ButtonKind::Secondary, label, f)
    }

    // Why: a page with several callouts names each one's action, and the
    // one thing a page asks for (allow, sign in) is its primary.
    #[must_use]
    pub fn action_keyed<S: 'static>(
        mut self,
        key: impl Into<String>,
        kind: ButtonKind,
        label: impl Into<String>,
        f: impl Fn(&mut S) + 'static,
    ) -> Self {
        self.action = Some(action(kind, (key.into(), label.into()), f));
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
            block = block.child(row().child(action(t, self.class)));
        }
        block
    }
}
