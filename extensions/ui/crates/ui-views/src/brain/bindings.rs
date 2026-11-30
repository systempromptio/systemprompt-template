//! Every Brain intent on a key or in the command palette, in the table shape
//! the transcript's uses. A decision is one key on the focused proposal.

use super::BrainIntent;
use crate::transcript::{Binding, IntoMake, Make, chord, palette};

impl IntoMake<Self> for BrainIntent {
    fn into_make(self) -> Make<Self> {
        Make::Plain(self)
    }
}

// Why: the card draws these as keycaps beside its buttons, so the table
// and the card name one binding.
pub const ACCEPT_KEY: &str = "A";
pub const REJECT_KEY: &str = "R";

#[must_use]
pub fn brain_bindings() -> Vec<Binding<BrainIntent>> {
    vec![
        chord(BrainIntent::OpenFact, "Enter"),
        chord(BrainIntent::CloseFact, "Escape"),
        chord(BrainIntent::Accept, ACCEPT_KEY),
        chord(BrainIntent::Reject, REJECT_KEY),
        palette(BrainIntent::ToggleFilter, "Toggle this filter"),
        palette(BrainIntent::ClearFilters, "Clear the Brain filters"),
        chord(BrainIntent::Search, "Mod+F"),
        palette(BrainIntent::LoadMore, "Load more facts"),
        chord(BrainIntent::RetryLoad, "Mod+R"),
        palette(BrainIntent::RetryLoad, "Reload the Brain"),
        palette(BrainIntent::OpenInstance, "Open the instance's settings"),
        palette(BrainIntent::AskForAccess, "Ask for access to the Brain"),
    ]
}
