//! Every list intent on a key or in the command palette.

use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::multiselect::Pick;

use crate::scheduled::ScheduledIntent;
use crate::scheduled::model::{RoutineSort, ScheduledTab};
use crate::scheduled::proposals::ProposalWords;
use crate::scheduled::strings::{ScheduledWords as W, word};
use crate::transcript::{Binding, IntoMake, Make, chord, palette};

impl IntoMake<Self> for ScheduledIntent {
    fn into_make(self) -> Make<Self> {
        Make::Plain(self)
    }
}

#[must_use]
pub fn scheduled_list_bindings(locale: Locale) -> Vec<Binding<ScheduledIntent>> {
    let say = |key: W| word(locale, key);
    vec![
        chord(ScheduledIntent::NewTask, "Mod+N"),
        palette(ScheduledIntent::NewTask, say(W::CmdNew)),
        palette(
            ScheduledIntent::CreateWithChat,
            ProposalWords::CmdCreateWithChat.text(locale),
        ),
        chord(ScheduledIntent::Search, "Mod+F"),
        palette(ScheduledIntent::Search, say(W::CmdSearch)),
        palette(ScheduledIntent::ClearSearch, say(W::CmdClearSearch)),
        palette(
            ScheduledIntent::ShowTab(ScheduledTab::Mine),
            say(W::CmdShowMine),
        ),
        palette(
            ScheduledIntent::ShowTab(ScheduledTab::Shared),
            say(W::CmdShowShared),
        ),
        palette(
            ScheduledIntent::ShowTab(ScheduledTab::Cloud),
            say(W::CmdShowCloud),
        ),
        palette(
            ScheduledIntent::ShowTab(ScheduledTab::Paused),
            say(W::CmdShowPaused),
        ),
        palette(ScheduledIntent::PickStates(Pick::All), say(W::CmdAllStates)),
        palette(ScheduledIntent::PickOwners(Pick::All), say(W::CmdAllOwners)),
        palette(
            ScheduledIntent::SortBy(RoutineSort::Name),
            say(W::CmdSortName),
        ),
        palette(
            ScheduledIntent::SortBy(RoutineSort::NextRun),
            say(W::CmdSortNext),
        ),
        palette(
            ScheduledIntent::SortBy(RoutineSort::LastRun),
            say(W::CmdSortLast),
        ),
        chord(ScheduledIntent::Retry, "Mod+R"),
        palette(ScheduledIntent::Retry, say(W::CmdRetry)),
        chord(ScheduledIntent::Open, "Enter"),
        palette(ScheduledIntent::Open, say(W::CmdOpen)),
        chord(ScheduledIntent::ToggleMenu, "Shift+F10"),
        palette(ScheduledIntent::ToggleMenu, say(W::CmdMenu)),
        chord(ScheduledIntent::CloseMenu, "Escape"),
        palette(ScheduledIntent::CloseMenu, say(W::CmdCloseMenu)),
        palette(ScheduledIntent::RunNow, say(W::CmdRunNow)),
        palette(ScheduledIntent::Pause, say(W::CmdPause)),
        palette(ScheduledIntent::Resume, say(W::CmdResume)),
        palette(ScheduledIntent::Duplicate, say(W::CmdDuplicate)),
        palette(ScheduledIntent::MoveHere, say(W::CmdMoveHere)),
        chord(ScheduledIntent::AskDelete, "Delete"),
        palette(ScheduledIntent::AskDelete, say(W::CmdDelete)),
        palette(ScheduledIntent::ConfirmDelete, say(W::CmdConfirmDelete)),
        palette(ScheduledIntent::CancelDelete, say(W::CmdCancelDelete)),
        chord(ScheduledIntent::ToggleSelect, "Space"),
        palette(ScheduledIntent::ToggleSelect, say(W::CmdSelect)),
        chord(ScheduledIntent::SelectAll, "Mod+A"),
        palette(ScheduledIntent::SelectAll, say(W::SelectAll)),
        palette(ScheduledIntent::ClearSelection, say(W::ClearSelection)),
        palette(ScheduledIntent::PauseSelected, say(W::PauseSelected)),
        palette(ScheduledIntent::ResumeSelected, say(W::ResumeSelected)),
        palette(ScheduledIntent::AskDeleteSelected, say(W::DeleteSelected)),
    ]
}
