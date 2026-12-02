//! Every governance intent on a key or in the command palette, in the
//! table shape the transcript's uses.

use systemprompt_screens::governance::Fix;

use super::{GovernanceIntent, strings};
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
    vec![
        palette(GovernanceIntent::FixSync(FIX), strings::CMD_FIX),
        palette(GovernanceIntent::OpenInstance, strings::CMD_INSTANCE),
        palette(GovernanceIntent::AskForAccess, strings::CMD_ASK),
        chord(GovernanceIntent::OpenRule, "Enter"),
        chord(GovernanceIntent::OpenDecision, "Enter"),
        palette(GovernanceIntent::OpenDecision, strings::CMD_DECISION),
        palette(GovernanceIntent::OpenRule, strings::CMD_RULE),
        palette(GovernanceIntent::OpenRules, strings::CMD_RULES),
        palette(GovernanceIntent::OpenDecision, "Open this decision"),
        chord(GovernanceIntent::RetryLoad, "Mod+R"),
        palette(GovernanceIntent::RetryLoad, strings::CMD_RETRY),
    ]
}
