//! The frame a request stands in when it takes the composer's place:
//!
//! a title row (with the request's place in the queue and the expand toggle), a
//! body whose height is capped and scrolls, one row of actions with exactly one
//! primary, and a quiet line naming the keys that answer it.
//!
//! It is drawn on the composer's own surface (the floating fill, the control
//! radius, a hairline edge), so it reads as the composer's place and not as a
//! card over the conversation. It knows no domain types: the caller names every
//! word and every press.
//!
//! Motion (Fluent, `05-native-feel.md` section 4): what the frame holds
//! cross-fades in place when the held request changes
//! ([`crate::motion::overlay`], keyed by the request), the frame's height
//! moves on the disclosure spring ([`crate::motion::disclosure`]), and an
//! arriving request glows its edge once ([`crate::effects::arrival`], S3).
//! Rune lands all three at once under reduced motion, and the glow is off
//! wherever the signature moments are.

mod action;
mod parts;
#[cfg(test)]
mod tests;

pub use action::{FrameAction, FrameActionKind};

use crate::size_class::SizeClass;
use crate::surface::{self, Elevation};
use crate::theme::Tokens;
use crate::theme::rune::{El, LiveRegion, col};
use crate::{effects, motion};

// Why: the stable key of the frame's surface; what it holds is keyed by
// the request, so a new request cross-fades in under the same surface.
pub const FRAME_KEY: &str = "dock-frame";

/// The request's place in the queue (`at` from 1) and the controls that
/// step through it, drawn only when more than one waits.
#[expect(
    missing_debug_implementations,
    reason = "Rune elements and callbacks have no Debug"
)]
pub struct FrameQueue {
    pub at: usize,
    pub of: usize,
    pub words: String,
    pub previous: FrameAction,
    pub next: FrameAction,
}

/// A key, in the kit's neutral notation, and what it does.
#[derive(Debug)]
pub struct KeyHint {
    pub keys: &'static str,
    pub does: String,
}

/// Whether the body is expanded past its cap, and the control that toggles
/// it.
#[expect(
    missing_debug_implementations,
    reason = "Rune elements and callbacks have no Debug"
)]
pub struct FrameExpand {
    pub expanded: bool,
    pub toggle: FrameAction,
}

/// Everything a dock frame shows.
#[expect(
    missing_debug_implementations,
    reason = "Rune elements and callbacks have no Debug"
)]
pub struct DockFrame {
    key: String,
    title: String,
    lead: Option<String>,
    announce: Option<(String, LiveRegion)>,
    top: Vec<El>,
    body: Vec<El>,
    actions: Vec<FrameAction>,
    hints: Vec<KeyHint>,
    queue: Option<FrameQueue>,
    expand: Option<FrameExpand>,
    size: SizeClass,
    busy: bool,
    cap: Option<f32>,
    arrival: bool,
}

impl DockFrame {
    // Why: `key` names the request the frame holds, so a different request
    // is a different element that cross-fades in.
    pub fn new(key: impl Into<String>, title: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            title: title.into(),
            lead: None,
            announce: None,
            top: Vec::new(),
            body: Vec::new(),
            actions: Vec::new(),
            hints: Vec::new(),
            queue: None,
            expand: None,
            size: SizeClass::Regular,
            busy: false,
            cap: None,
            arrival: false,
        }
    }

    #[must_use]
    pub fn lead(mut self, lead: impl Into<String>) -> Self {
        self.lead = Some(lead.into());
        self
    }

    // Why: the heading group's name, read out with the politeness given
    // when the request is new (assertive for something that blocks).
    #[must_use]
    pub fn announce(mut self, words: impl Into<String>, live: LiveRegion) -> Self {
        self.announce = Some((words.into(), live));
        self
    }

    // Why: what sits above the title inside the frame: a sheet's grabber.
    #[must_use]
    pub fn top(mut self, el: El) -> Self {
        self.top.push(el);
        self
    }

    #[must_use]
    pub fn child(mut self, el: El) -> Self {
        self.body.push(el);
        self
    }

    #[must_use]
    pub fn children(mut self, els: impl IntoIterator<Item = El>) -> Self {
        self.body.extend(els);
        self
    }

    #[must_use]
    pub fn action(mut self, action: FrameAction) -> Self {
        self.actions.push(action);
        self
    }

    #[must_use]
    pub fn actions(mut self, actions: impl IntoIterator<Item = FrameAction>) -> Self {
        self.actions.extend(actions);
        self
    }

    #[must_use]
    pub fn hints(mut self, hints: impl IntoIterator<Item = KeyHint>) -> Self {
        self.hints.extend(hints);
        self
    }

    #[must_use]
    pub fn queue(mut self, queue: FrameQueue) -> Self {
        self.queue = Some(queue);
        self
    }

    #[must_use]
    pub fn expand(mut self, expand: FrameExpand) -> Self {
        self.expand = Some(expand);
        self
    }

    #[must_use]
    pub const fn size_class(mut self, size: SizeClass) -> Self {
        self.size = size;
        self
    }

    #[must_use]
    pub const fn busy(mut self, busy: bool) -> Self {
        self.busy = busy;
        self
    }

    // Why: the body's most height before it scrolls (about 45 percent of
    // the pane, which the caller knows); expanded lifts it.
    #[must_use]
    pub const fn cap(mut self, cap: f32) -> Self {
        self.cap = Some(cap);
        self
    }

    #[must_use]
    pub const fn arrival(mut self, arrival: bool) -> Self {
        self.arrival = arrival;
        self
    }

    pub fn build(self, t: &Tokens) -> El {
        let s = &t.layout.space;
        let size = self.size;
        let key = self.key;
        let expanded = self.expand.as_ref().is_some_and(|e| e.expanded);
        let mut heading = col()
            .key(format!("{key}-head"))
            .role("group")
            .w_full()
            .gap(s.xs)
            .children(self.top)
            .child(parts::title_row(
                t,
                &key,
                parts::Heading {
                    title: self.title,
                    lead: self.lead,
                    queue: self.queue,
                    expand: self.expand,
                },
                size,
            ));
        if let Some((words, live)) = self.announce {
            heading = heading.label(words).live_region(live);
        }
        let cap = self.cap.filter(|_| !expanded);
        let content = col()
            .key(key.clone())
            .w_full()
            .gap(s.sm)
            .busy(self.busy)
            .child(heading)
            .child(parts::body(t, &key, self.body, cap))
            .child(parts::actions(t, &key, self.actions, size))
            .children(parts::hints(t, &key, &self.hints, size));
        let swap = motion::overlay(t, motion::still(content));
        let (top, bottom) = if size.is_compact() {
            (s.sm, s.sm)
        } else {
            (s.md, s.sm)
        };
        let edge = t.layout.hairline;
        let surface = col()
            .key(FRAME_KEY)
            .w_full()
            .px(s.md)
            .pt(top)
            .pb(bottom)
            .fill(surface::fill(t, Elevation::Floating))
            .radius(t.layout.control_radius)
            .border(edge, t.kit.c.border_base)
            .child(swap);
        let surface = motion::disclosure(t, surface);
        if self.arrival {
            effects::arrival(t, surface)
        } else {
            surface
        }
    }
}
