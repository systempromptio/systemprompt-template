//! Every Brain intent on a key or in the command palette, in the table shape
//! the transcript's uses. A decision is one key on the focused proposal.

use systemprompt_ui_components::graph::GraphIntent;
use systemprompt_ui_components::locale::{Catalogue, Locale};

use super::BrainIntent;
use super::model::BrainLayout;
use super::strings::BrainWords as W;
use crate::transcript::{Binding, IntoMake, Make, chord, palette};

impl IntoMake<Self> for BrainIntent {
    fn into_make(self) -> Make<Self> {
        Make::Plain(self)
    }
}

// Why: the row's Accept and Reject tooltips name these keys, so the table
// and the row name one binding.
pub const ACCEPT_KEY: &str = "A";
pub const REJECT_KEY: &str = "R";

#[must_use]
pub fn brain_bindings() -> Vec<Binding<BrainIntent>> {
    brain_bindings_in(Locale::En)
}

// Why: the palette names each command in the app's language; the key table
// is the same in every one.
#[must_use]
pub fn brain_bindings_in(locale: Locale) -> Vec<Binding<BrainIntent>> {
    vec![
        chord(BrainIntent::OpenFact, "Enter"),
        chord(BrainIntent::CloseFact, "Escape"),
        chord(BrainIntent::Accept, ACCEPT_KEY),
        chord(BrainIntent::Reject, REJECT_KEY),
        palette(BrainIntent::Confirm, W::CmdConfirm.text(locale)),
        palette(BrainIntent::TogglePin, W::CmdPin.text(locale)),
        palette(BrainIntent::AskRemove, W::CmdRemove.text(locale)),
        palette(BrainIntent::Remove, W::CmdRemoveYes.text(locale)),
        palette(BrainIntent::KeepFact, W::CmdKeep.text(locale)),
        palette(
            BrainIntent::Show(BrainLayout::Cards),
            W::CmdShowCards.text(locale),
        ),
        palette(
            BrainIntent::Show(BrainLayout::Graph),
            W::CmdShowGraph.text(locale),
        ),
        palette(
            BrainIntent::Graph(GraphIntent::Clear),
            W::CmdClearGraph.text(locale),
        ),
        palette(BrainIntent::ToggleFilter, W::CmdToggleFilter.text(locale)),
        palette(BrainIntent::ClearFilters, W::CmdClearFilters.text(locale)),
        chord(BrainIntent::Search, "Mod+F"),
        palette(BrainIntent::LoadMore, W::LoadMore.text(locale)),
        chord(BrainIntent::RetryLoad, "Mod+R"),
        palette(BrainIntent::RetryLoad, W::CmdReload.text(locale)),
        palette(BrainIntent::OpenInstance, W::CmdOpenInstance.text(locale)),
        palette(BrainIntent::AskForAccess, W::CmdAsk.text(locale)),
    ]
}
