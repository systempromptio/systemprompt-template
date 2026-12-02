//! Every routine proposal intent in the command palette; each takes the
//! card in focus.

use systemprompt_ui_components::locale::{Catalogue, Locale};

use super::RoutineProposalIntent;
use super::words::ProposalWords as W;
use crate::transcript::{Binding, palette};

#[must_use]
pub fn routine_proposal_bindings_in(locale: Locale) -> Vec<Binding<RoutineProposalIntent>> {
    let say = |key: W| key.text(locale);
    vec![
        palette(RoutineProposalIntent::Accept, say(W::CmdAccept)),
        palette(RoutineProposalIntent::Edit, say(W::CmdEdit)),
        palette(RoutineProposalIntent::CancelEdit, say(W::CmdCancelEdit)),
        palette(RoutineProposalIntent::OpenReject, say(W::CmdOpenReject)),
        palette(RoutineProposalIntent::CancelReject, say(W::CmdCancelReject)),
        palette(RoutineProposalIntent::reject, say(W::CmdReject)),
        palette(RoutineProposalIntent::ToggleInput, say(W::CmdToggleInput)),
        palette(
            RoutineProposalIntent::OpenCredentials,
            say(W::CmdCredentials),
        ),
    ]
}
