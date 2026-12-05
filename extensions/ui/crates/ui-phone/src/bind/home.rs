//! Home: the phase line and the suggested destinations with their counts.

use systemprompt_mobile::HomeSnapshot;
use systemprompt_ui_components::locale::Catalogue;

use super::talk::admitted;
use super::words::phase;
use crate::model::Suggestion;
use crate::route::Destination;
use crate::state::PhoneState;
use crate::view::words::ShellWords as W;

fn count<T>(part: Option<&Vec<T>>) -> u32 {
    part.map_or(0, |items| u32::try_from(items.len()).unwrap_or(u32::MAX))
}

pub(super) fn home(s: &mut PhoneState, snapshot: &HomeSnapshot) {
    s.home.phase = phase(s.locale, &snapshot.phase);
    s.home.suggestions = admitted(&snapshot.admitted)
        .destinations()
        .into_iter()
        .filter(|d| d.suggested())
        .map(|destination| Suggestion {
            destination,
            label: W::of(destination).text(s.locale).to_owned(),
            count: match destination {
                Destination::Approvals => count(snapshot.pending_approvals.as_ref()),
                Destination::Runs => count(snapshot.active_runs.as_ref()),
                Destination::Inbox => snapshot
                    .unread
                    .map_or(0, |unread| u32::try_from(unread.max(0)).unwrap_or(u32::MAX)),
                _ => 0,
            },
        })
        .collect();
    if let Some(agents) = &snapshot.agents {
        super::chat::agents(s, agents, true);
    }
}
