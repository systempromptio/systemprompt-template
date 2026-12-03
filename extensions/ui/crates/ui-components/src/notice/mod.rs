//! The error and notice grammar: three components and no others.
//!
//! - [`InlineNotice`]: one muted line with an optional action, inside the
//!   component or list that failed. Use it for a recoverable error (a list that
//!   did not load, a preview that failed) where the rest of the screen still
//!   works. Never red, never boxed.
//! - [`ConnectionStrip`]: one amber band for the instance being offline or
//!   unreachable, with when the work was last saved and one action. One per
//!   screen: it carries a fixed key, so a second one is a duplicate.
//! - [`Callout`]: a bordered block in danger, warning or info for a blocking
//!   failure or a refusal, with a title, the cause, the next step and one
//!   action. Use it only when the user cannot go on without reading it.
//!
//! A toast reports a change that already happened; it is not an error
//! surface.

mod callout;

pub use callout::{Callout, CalloutTone};

use crate::button::{ButtonKind, ButtonProps, ButtonSize};
use crate::feedback::Tone;
use crate::size_class::SizeClass;
use crate::theme::Tokens;
use crate::theme::rune::{El, row};
use crate::typography::{TextRole, role};

pub(crate) type Action = Box<dyn FnOnce(&Tokens, SizeClass) -> El>;

pub(crate) const ACTION_KEY: &str = "action";

pub(crate) fn action<S: 'static>(
    kind: ButtonKind,
    (key, label): (String, String),
    f: impl Fn(&mut S) + 'static,
) -> Action {
    // Why: a dense control where a pointer presses it; at Compact it is
    // held to the touch target.
    Box::new(move |t: &Tokens, class: SizeClass| {
        let button = ButtonProps::new(key, label).kind(kind);
        if class.is_compact() {
            let hit = class.hit_target(t);
            button
                .size(ButtonSize::Large)
                .view(t, f)
                .min_h(hit)
                .min_w(hit)
        } else {
            button.size(ButtonSize::Small).view(t, f)
        }
    })
}

crate::opaque_debug!(InlineNotice);

/// One muted line, with an optional action, for a part that failed.
pub struct InlineNotice {
    key: String,
    message: String,
    class: SizeClass,
    action: Option<Action>,
}

impl InlineNotice {
    pub fn new(key: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            message: message.into(),
            class: SizeClass::Regular,
            action: None,
        }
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
        self.action_keyed(ACTION_KEY, label, f)
    }

    // Why: a page with several notices names each one's action.
    #[must_use]
    pub fn action_keyed<S: 'static>(
        mut self,
        key: impl Into<String>,
        label: impl Into<String>,
        f: impl Fn(&mut S) + 'static,
    ) -> Self {
        self.action = Some(action(ButtonKind::Ghost, (key.into(), label.into()), f));
        self
    }

    pub fn build(self, t: &Tokens) -> El {
        let s = &t.layout.space;
        let mut el = row()
            .key(self.key)
            .role("status")
            .label(self.message.clone())
            .w_full()
            .gap(s.xs)
            .center_y()
            .child(
                role(t, self.class, TextRole::Meta, self.message)
                    .key("message")
                    .wrap()
                    .shrink()
                    .a11y_hidden(),
            );
        if let Some(action) = self.action {
            el = el.child(action(t, self.class));
        }
        el
    }
}

// Why: one strip per screen; the fixed key makes a second a duplicate.
pub const CONNECTION_STRIP_KEY: &str = "connection-strip";

crate::opaque_debug!(ConnectionStrip);

/// The amber band for an instance that is offline or unreachable.
pub struct ConnectionStrip {
    message: String,
    saved: Option<String>,
    class: SizeClass,
    action: Option<Action>,
}

impl ConnectionStrip {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            saved: None,
            class: SizeClass::Regular,
            action: None,
        }
    }

    // Why: the caller's words for when the work was last saved ("Saved
    // 2 min ago"), so the user knows what is safe.
    #[must_use]
    pub fn saved(mut self, saved: impl Into<String>) -> Self {
        self.saved = Some(saved.into());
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
        let words = (ACTION_KEY.to_owned(), label.into());
        self.action = Some(action(ButtonKind::Secondary, words, f));
        self
    }

    pub fn build(self, t: &Tokens) -> El {
        let s = &t.layout.space;
        let tone = Tone::Warning.colors(t);
        let name = match &self.saved {
            Some(saved) => format!("{}. {saved}", self.message),
            None => self.message.clone(),
        };
        let mut copy = row()
            .key("copy")
            .grow(1.0)
            .shrink()
            .min_w(s.none)
            .gap(s.sm)
            .center_y()
            .a11y_hidden()
            .child(
                role(t, self.class, TextRole::BodyStrong, self.message)
                    .key("message")
                    .color(tone.fg),
            );
        if let Some(saved) = self.saved {
            copy = copy.child(
                role(t, self.class, TextRole::Meta, saved)
                    .key("saved")
                    .color(tone.fg)
                    .truncate(),
            );
        }
        let mut band = row()
            .key(CONNECTION_STRIP_KEY)
            .role("status")
            .label(name)
            .w_full()
            .px(s.md)
            .py(s.xs)
            .gap(s.sm)
            .center_y()
            .fill(tone.bg)
            .border_sides(
                [s.none, s.none, crate::layout::hairline(t), s.none],
                tone.border,
            )
            .child(copy);
        if let Some(action) = self.action {
            band = band.child(action(t, self.class));
        }
        band
    }
}
