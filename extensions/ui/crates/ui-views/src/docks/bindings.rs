//! Every dock intent on a key or in the command palette, in the table shape
//! the transcript's uses, written in the kit's platform notation. An
//! approval answers on the approval card's own keys (Mod+Enter, Mod+Backspace,
//! A, then Escape to back out of widening); digits pick a question's
//! options and Enter answers it.

use super::{DockIntent, strings};
use crate::transcript::{Binding, IntoMake, Make, chord, palette};

impl IntoMake<Self> for DockIntent {
    fn into_make(self) -> Make<Self> {
        Make::Plain(self)
    }
}

pub const APPROVE_KEYS: &str = "Mod+Enter";
pub const DENY_KEYS: &str = "Mod+Backspace";
pub const ALWAYS_KEYS: &str = "A";

#[must_use]
pub fn dock_bindings() -> Vec<Binding<DockIntent>> {
    vec![
        chord(DockIntent::Approve, APPROVE_KEYS),
        chord(DockIntent::Deny, DENY_KEYS),
        chord(DockIntent::Widen, ALWAYS_KEYS),
        chord(DockIntent::ConfirmWiden, APPROVE_KEYS),
        chord(DockIntent::CancelWiden, "Escape"),
        chord(DockIntent::ToggleOption, "1"),
        chord(DockIntent::Answer, "Enter"),
        chord(DockIntent::Dismiss, "Escape"),
        chord(DockIntent::Collapse, "Escape"),
        chord(DockIntent::FocusDock, "Mod+Shift+A"),
        palette(DockIntent::BringForward, strings::BRING_FORWARD),
        palette(DockIntent::Collapse, strings::HIDE),
        palette(DockIntent::Expand, strings::UNHIDE),
        palette(DockIntent::FocusDock, strings::FOCUS),
        palette(DockIntent::Approve, strings::APPROVE_HEAD),
        palette(DockIntent::Deny, strings::DENY_HEAD),
    ]
}
