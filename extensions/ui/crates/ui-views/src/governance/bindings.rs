//! Every governance intent on a key or in the command palette, in the
//! table shape the transcript's uses.

use systemprompt_screens::governance::Fix;
use systemprompt_ui_components::locale::Locale;

use super::GovernanceIntent;
use super::strings::{GovernanceWords as W, word};
use crate::transcript::{Binding, IntoMake, Make, chord, palette};

impl IntoMake<Self> for GovernanceIntent {
    fn into_make(self) -> Make<Self> {
        Make::Plain(self)
    }
}

// Why: from the palette a fix is a sync now; the line's own button carries
// the fix the failure asks for.
const FIX: Fix = Fix::SyncNow;

#[must_use]
pub fn governance_bindings() -> Vec<Binding<GovernanceIntent>> {
    governance_bindings_in(Locale::En)
}

#[must_use]
pub fn governance_bindings_in(locale: Locale) -> Vec<Binding<GovernanceIntent>> {
    let say = |key: W| word(locale, key);
    vec![
        palette(GovernanceIntent::FixSync(FIX), say(W::CmdFix)),
        palette(GovernanceIntent::OpenInstance, say(W::CmdInstance)),
        palette(GovernanceIntent::AskForAccess, say(W::CmdAsk)),
        chord(GovernanceIntent::OpenRule, "Enter"),
        chord(GovernanceIntent::OpenDecision, "Enter"),
        palette(GovernanceIntent::OpenDecision, say(W::CmdDecision)),
        palette(GovernanceIntent::OpenRule, say(W::CmdRule)),
        palette(GovernanceIntent::OpenRules, say(W::CmdRules)),
        palette(GovernanceIntent::OpenDecision, say(W::CmdThisDecision)),
        chord(GovernanceIntent::RetryLoad, "Mod+R"),
        palette(GovernanceIntent::RetryLoad, say(W::CmdRetry)),
        chord(GovernanceIntent::SearchDecisions, "Mod+F"),
        palette(GovernanceIntent::SearchDecisions, say(W::CmdSearch)),
        palette(
            GovernanceIntent::ClearDecisionSearch,
            say(W::CmdClearSearch),
        ),
        palette(GovernanceIntent::ShowAllDecisions, say(W::CmdShowAll)),
        palette(GovernanceIntent::ShowAllowed, say(W::CmdShowAllowed)),
        palette(GovernanceIntent::ShowDenied, say(W::CmdShowDenied)),
        palette(GovernanceIntent::ShowThisSession, say(W::CmdShowSession)),
    ]
}
