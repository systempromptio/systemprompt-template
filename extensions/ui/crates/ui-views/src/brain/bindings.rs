//! Every Brain intent on a key or in the command palette.

use systemprompt_ui_components::graph::GraphIntent;
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::multiselect::Pick;

use super::BrainIntent;
use super::model::{BrainLayout, BrainTab, RecallAudience};
use super::strings::BrainWords as W;
use crate::transcript::{Binding, IntoMake, Make, chord, palette};

impl IntoMake<Self> for BrainIntent {
    fn into_make(self) -> Make<Self> {
        Make::Plain(self)
    }
}

pub const ACCEPT_KEY: &str = "A";
pub const REJECT_KEY: &str = "R";

#[must_use]
pub fn brain_bindings() -> Vec<Binding<BrainIntent>> {
    brain_bindings_in(Locale::En)
}

fn tabs(locale: Locale) -> Vec<Binding<BrainIntent>> {
    vec![
        palette(
            BrainIntent::Tab(BrainTab::Overview),
            W::CmdTabOverview.text(locale),
        ),
        palette(
            BrainIntent::Tab(BrainTab::Facts),
            W::CmdTabFacts.text(locale),
        ),
        palette(
            BrainIntent::Tab(BrainTab::Graph),
            W::CmdTabGraph.text(locale),
        ),
        palette(
            BrainIntent::Tab(BrainTab::Activity),
            W::CmdTabActivity.text(locale),
        ),
        palette(
            BrainIntent::Tab(BrainTab::Review),
            W::CmdTabReview.text(locale),
        ),
        palette(
            BrainIntent::Show(BrainLayout::List),
            W::CmdShowList.text(locale),
        ),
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
        palette(
            BrainIntent::Audience(RecallAudience::Mine),
            W::CmdMine.text(locale),
        ),
        palette(
            BrainIntent::Audience(RecallAudience::Everyone),
            W::CmdEveryone.text(locale),
        ),
        palette(BrainIntent::OpenRecall, W::CmdOpenRecall.text(locale)),
    ]
}

fn facts(locale: Locale) -> Vec<Binding<BrainIntent>> {
    vec![
        palette(BrainIntent::Confirm, W::CmdConfirm.text(locale)),
        palette(BrainIntent::TogglePin, W::CmdPin.text(locale)),
        palette(BrainIntent::AskRemove, W::CmdRemove.text(locale)),
        palette(BrainIntent::Remove, W::CmdRemoveYes.text(locale)),
        palette(BrainIntent::KeepFact, W::CmdKeep.text(locale)),
        palette(BrainIntent::AskDispute, W::CmdAskDispute.text(locale)),
        palette(BrainIntent::dispute, W::CmdDispute.text(locale)),
        palette(BrainIntent::ToggleFilter, W::CmdToggleFilter.text(locale)),
        palette(BrainIntent::Kinds(Pick::All), W::CmdAllKinds.text(locale)),
        palette(BrainIntent::OpenKind, W::CmdOpenKind.text(locale)),
        palette(BrainIntent::ClearFilters, W::CmdClearFilters.text(locale)),
        palette(BrainIntent::AddFact, W::CmdAddFact.text(locale)),
        palette(BrainIntent::FormKind, W::CmdFormKind.text(locale)),
        palette(BrainIntent::SubmitFact, W::CmdSubmitFact.text(locale)),
        palette(BrainIntent::CloseForm, W::CmdCloseForm.text(locale)),
    ]
}

#[must_use]
pub fn brain_bindings_in(locale: Locale) -> Vec<Binding<BrainIntent>> {
    let mut table = vec![
        chord(BrainIntent::OpenFact, "Enter"),
        chord(BrainIntent::CloseFact, "Escape"),
        chord(BrainIntent::Accept, ACCEPT_KEY),
        chord(BrainIntent::Reject, REJECT_KEY),
        chord(BrainIntent::Search, "Mod+F"),
        palette(BrainIntent::LoadMore, W::LoadMore.text(locale)),
        chord(BrainIntent::RetryLoad, "Mod+R"),
        palette(BrainIntent::RetryLoad, W::CmdReload.text(locale)),
        palette(BrainIntent::OpenInstance, W::CmdOpenInstance.text(locale)),
    ];
    table.extend(tabs(locale));
    table.extend(facts(locale));
    table
}
