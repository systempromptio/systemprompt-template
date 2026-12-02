//! Who answers a dialog's ways of leaving.
//!
//! Escape goes first to an open inner
//! popup (a select, a menu) that owns it, then to the dialog; Escape, a
//! backdrop press and the close button all ask the dirty guard, which closes
//! a clean dialog and asks before dropping edits. At Compact the dialog is a
//! full sheet with its buttons pinned to the foot.

mod action;
mod strings;
#[cfg(test)]
mod tests;
mod view;
#[cfg(test)]
mod view_tests;

pub use action::SheetAction;
pub use strings::SheetWords;
pub use view::SheetDialog;

use crate::size_class::SizeClass;

/// How the dialog is presented.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Presentation {
    Centred,
    Sheet,
}

#[must_use]
pub const fn presentation(class: SizeClass) -> Presentation {
    match class {
        SizeClass::Compact => Presentation::Sheet,
        SizeClass::Regular | SizeClass::Wide => Presentation::Centred,
    }
}

/// A way of leaving the dialog.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Leave {
    Escape,
    Backdrop,
    CloseButton,
}

/// What a way of leaving does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    CloseInner,
    Close,
    Confirm,
}

/// The dialog's guard state.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Guard {
    pub dirty: bool,
    pub inner_open: bool,
}

impl Guard {
    #[must_use]
    pub const fn leave(self, via: Leave) -> Outcome {
        if matches!(via, Leave::Escape) && self.inner_open {
            return Outcome::CloseInner;
        }
        if self.dirty {
            Outcome::Confirm
        } else {
            Outcome::Close
        }
    }
}
