//! Every run viewer and runs panel intent in the command palette, in the
//! table shape the transcript's uses. Opening a run takes the focused row.

use systemprompt_ui_components::locale::{Catalogue, Locale};

use super::words::RunViewWords as W;
use super::{RunViewIntent, RunsFilter, RunsPanelIntent, RunsScope};
use crate::transcript::{Binding, IntoMake, Make, palette};

impl IntoMake<Self> for RunViewIntent {
    fn into_make(self) -> Make<Self> {
        Make::Plain(self)
    }
}

impl IntoMake<Self> for RunsPanelIntent {
    fn into_make(self) -> Make<Self> {
        Make::Plain(self)
    }
}

#[must_use]
pub fn run_view_bindings_in(locale: Locale) -> Vec<Binding<RunViewIntent>> {
    let say = |key: W| key.text(locale);
    vec![
        palette(RunViewIntent::Back, say(W::CmdBack)),
        palette(RunViewIntent::Cancel, say(W::CmdStop)),
        palette(RunViewIntent::Rerun, say(W::CmdRerun)),
        palette(RunViewIntent::Answer(0), say(W::CmdAnswerFirst)),
        palette(RunViewIntent::SendReply, say(W::CmdSendReply)),
        palette(RunViewIntent::ToggleLog, say(W::CmdToggleLog)),
        palette(RunViewIntent::OpenChat, say(W::CmdOpenChat)),
        palette(RunViewIntent::Retry, say(W::CmdRetry)),
        palette(RunViewIntent::AskAccess, say(W::CmdAskAccess)),
        palette(RunViewIntent::Edit, say(W::CmdEditTask)),
    ]
}

#[must_use]
pub fn runs_panel_bindings_in(locale: Locale) -> Vec<Binding<RunsPanelIntent>> {
    let say = |key: W| key.text(locale);
    vec![
        palette(RunsPanelIntent::Open, say(W::CmdOpen)),
        palette(RunsPanelIntent::Refresh, say(W::CmdRefresh)),
        palette(RunsPanelIntent::More, say(W::CmdMore)),
        palette(
            RunsPanelIntent::Scope(RunsScope::Routine),
            say(W::CmdScopeRoutine),
        ),
        palette(
            RunsPanelIntent::Scope(RunsScope::Every),
            say(W::CmdScopeEvery),
        ),
        palette(
            RunsPanelIntent::Filter(RunsFilter::All),
            say(W::CmdFilterAll),
        ),
        palette(
            RunsPanelIntent::Filter(RunsFilter::Live),
            say(W::CmdFilterLive),
        ),
        palette(
            RunsPanelIntent::Filter(RunsFilter::NeedsYou),
            say(W::CmdFilterNeedsYou),
        ),
        palette(
            RunsPanelIntent::Filter(RunsFilter::Failed),
            say(W::CmdFilterFailed),
        ),
        palette(
            RunsPanelIntent::Filter(RunsFilter::Done),
            say(W::CmdFilterDone),
        ),
        palette(RunsPanelIntent::AskAccess, say(W::CmdAskAccess)),
    ]
}
