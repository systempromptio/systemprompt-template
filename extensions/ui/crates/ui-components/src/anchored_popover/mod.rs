//! The close rules of a popover anchored to a rectangle or a selection.
//!
//! A new
//! spot moves it there unless something is written in it, a press outside
//! closes an empty one and keeps a written one, and Escape always closes it.
//! A paused surface opens nothing.

mod strings;
#[cfg(test)]
mod tests;
mod view;
#[cfg(test)]
mod view_tests;

pub use strings::PopoverWords;
pub use view::{Access, AnchoredPopover};

/// Where the popover sits, in window points.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Anchor {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

/// An anchored popover's state: where it shows and what is written in it.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AnchoredState {
    spot: Option<Anchor>,
    draft: String,
    paused: bool,
}

impl AnchoredState {
    #[must_use]
    pub const fn spot(&self) -> Option<Anchor> {
        self.spot
    }

    #[must_use]
    pub fn draft(&self) -> &str {
        &self.draft
    }

    pub fn set_draft(&mut self, draft: impl Into<String>) {
        self.draft = draft.into();
    }

    pub const fn set_paused(&mut self, paused: bool) {
        self.paused = paused;
    }

    fn written(&self) -> bool {
        !self.draft.trim().is_empty()
    }

    pub fn close(&mut self) {
        self.spot = None;
        self.draft.clear();
    }

    pub fn offer(&mut self, at: Anchor) {
        if self.paused || self.written() {
            return;
        }
        self.spot = Some(at);
    }

    pub fn outside(&mut self) {
        if !self.written() {
            self.close();
        }
    }

    pub fn escape(&mut self) {
        self.close();
    }
}
