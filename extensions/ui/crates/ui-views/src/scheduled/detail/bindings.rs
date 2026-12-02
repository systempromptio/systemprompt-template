//! Every detail intent on a key or in the command palette.

use systemprompt_ui_components::locale::Locale;

use crate::scheduled::ScheduledIntent;
use crate::scheduled::strings::{ScheduledWords as W, word};
use crate::transcript::{Binding, chord, palette};

#[must_use]
pub fn scheduled_detail_bindings(locale: Locale) -> Vec<Binding<ScheduledIntent>> {
    let say = |key: W| word(locale, key);
    vec![
        chord(ScheduledIntent::Back, "Escape"),
        palette(ScheduledIntent::Back, say(W::CmdBack)),
        chord(ScheduledIntent::Edit, "Mod+E"),
        palette(ScheduledIntent::Edit, say(W::CmdEdit)),
        chord(ScheduledIntent::RunNow, "Mod+Enter"),
        palette(ScheduledIntent::RunNow, say(W::CmdRunNow)),
        palette(ScheduledIntent::ToggleEnabled, say(W::CmdToggleEnabled)),
        chord(ScheduledIntent::OpenRun, "Enter"),
        palette(ScheduledIntent::OpenRun, say(W::CmdOpenRun)),
        palette(ScheduledIntent::AllRuns, say(W::CmdAllRuns)),
        palette(ScheduledIntent::MoveHere, say(W::CmdMoveHere)),
        palette(ScheduledIntent::AskDelete, say(W::CmdDelete)),
        palette(ScheduledIntent::ConfirmDelete, say(W::CmdConfirmDelete)),
        palette(ScheduledIntent::CancelDelete, say(W::CmdCancelDelete)),
        chord(ScheduledIntent::Retry, "Mod+R"),
        palette(ScheduledIntent::Retry, say(W::CmdRetry)),
    ]
}
