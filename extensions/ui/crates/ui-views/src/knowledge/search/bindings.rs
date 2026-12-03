//! Every search intent on a key or in the command palette, in the table
//! shape the transcript's uses. Opening takes the focused result.

use systemprompt_ui_components::locale::{Catalogue, Locale};

use super::DocSearchIntent;
use crate::knowledge::strings::KnowledgeWords as W;
use crate::transcript::{Binding, IntoMake, Make, chord, palette};

impl IntoMake<Self> for DocSearchIntent {
    fn into_make(self) -> Make<Self> {
        Make::Plain(self)
    }
}

#[must_use]
pub fn doc_search_bindings(locale: Locale) -> Vec<Binding<DocSearchIntent>> {
    vec![
        chord(DocSearchIntent::Search, "Enter"),
        palette(DocSearchIntent::Search, W::Search.text(locale)),
        chord(DocSearchIntent::Ask, "Mod+Enter"),
        palette(DocSearchIntent::Ask, W::CmdAsk.text(locale)),
        chord(DocSearchIntent::Clear, "Escape"),
        palette(DocSearchIntent::Clear, W::CmdClear.text(locale)),
        palette(DocSearchIntent::Open, W::CmdOpenResult.text(locale)),
        chord(DocSearchIntent::FocusNext, "Down"),
        palette(DocSearchIntent::FocusNext, W::CmdNextResult.text(locale)),
        chord(DocSearchIntent::FocusPrevious, "Up"),
        palette(
            DocSearchIntent::FocusPrevious,
            W::CmdPreviousResult.text(locale),
        ),
        chord(DocSearchIntent::ToggleFilters, "Mod+Alt+F"),
        palette(
            DocSearchIntent::ToggleFilters,
            W::CmdToggleFilters.text(locale),
        ),
        palette(DocSearchIntent::ToggleSpace, W::CmdToggleSpace.text(locale)),
        palette(DocSearchIntent::AllSpaces, W::AllSpaces.text(locale)),
        palette(
            DocSearchIntent::PickLanguage,
            W::CmdPickLanguage.text(locale),
        ),
        palette(DocSearchIntent::AnyLanguage, W::CmdAnyLanguage.text(locale)),
        palette(DocSearchIntent::Retry, W::CmdRetrySearch.text(locale)),
    ]
}
