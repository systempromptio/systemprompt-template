//! Present full screen.
//!
//! A document alone with its window full screen, and back again
//! afterwards unless the person already had the window full screen. Rune
//! sets the state (`Tx::set_full_screen`) and reports it
//! (`Cx::is_full_screen`) on Windows, macOS and Linux; this module decides
//! what to ask and when Present ends, as plain data.

use systemprompt_ui_views::components::theme::rune::Tx;

/// Why Present ends.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PresentEnd {
    // Why: the view let go of Present (its Close, or the document went).
    Released,
    Escape,
    // Why: the window left full screen another way (the system's button).
    LeftElsewhere,
    Closed,
}

/// A key pressed while presenting, as far as Present cares.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PresentKey {
    Escape,
    Other,
}

/// A Present under way: whether it took the window full screen itself, and
/// whether full screen has been seen since (Windows and Linux confirm it a
/// moment after the ask).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Present {
    entered: bool,
    seen: bool,
}

impl Present {
    #[must_use]
    pub fn begin(full: bool) -> (Self, Option<bool>) {
        let entered = !full;
        (
            Self {
                entered,
                seen: full,
            },
            entered.then_some(true),
        )
    }

    pub fn observe(&mut self, full: bool) -> Option<PresentEnd> {
        if full {
            self.seen = true;
            return None;
        }
        self.seen.then_some(PresentEnd::LeftElsewhere)
    }

    #[must_use]
    pub fn key(key: PresentKey) -> Option<PresentEnd> {
        (key == PresentKey::Escape).then_some(PresentEnd::Escape)
    }

    #[must_use]
    pub fn end(self, why: PresentEnd) -> Option<bool> {
        let restore = matches!(why, PresentEnd::Released | PresentEnd::Escape);
        (restore && self.entered).then_some(false)
    }
}

pub fn apply(tx: &mut Tx, ask: Option<bool>) {
    if let Some(full) = ask {
        tx.set_full_screen(full);
    }
}

#[cfg(test)]
#[path = "full_screen_tests.rs"]
mod tests;
