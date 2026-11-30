//! Every dock intent on a key or in the command palette, in the table shape
//! the transcript's uses. Enter and Escape mean the head request's yes and
//! no; A starts widening an approval; digits pick a question's options.

use super::DockIntent;
use crate::transcript::{Binding, IntoMake, Make, chord, palette};

impl IntoMake<Self> for DockIntent {
    fn into_make(self) -> Make<Self> {
        Make::Plain(self)
    }
}

#[must_use]
pub fn dock_bindings() -> Vec<Binding<DockIntent>> {
    vec![
        chord(DockIntent::Approve, "Enter"),
        chord(DockIntent::Deny, "Escape"),
        chord(DockIntent::Widen, "A"),
        chord(DockIntent::ConfirmWiden, "Enter"),
        chord(DockIntent::CancelWiden, "Escape"),
        chord(DockIntent::ToggleOption, "1"),
        chord(DockIntent::Answer, "Cmd+Enter"),
        chord(DockIntent::Dismiss, "Escape"),
        chord(DockIntent::FocusDock, "Cmd+Shift+A"),
        palette(DockIntent::FocusDock, "Go to the waiting request"),
        palette(DockIntent::Approve, "Approve the waiting request"),
        palette(DockIntent::Deny, "Deny the waiting request"),
    ]
}
