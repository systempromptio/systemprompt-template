//! The proposal desk's requests as this window takes them in: a lookup is
//! answered at once, a card joins the dock, and a Cloud proposal waits on
//! Cloud access, then gives up with a reason if Cloud stays out of reach.

use std::time::Duration;

use systemprompt_routines::proposals::DeskEvent;

use super::super::runner::link;
use super::super::{Event, LiveApp};
use super::desks::DesksEvent;
use super::runs::proposals::ProposalCards;

// Why: long enough for an instance that is still signing in to answer, short
// of the agent's own patience.
const CLOUD_WAIT: Duration = Duration::from_secs(20);

pub(super) fn heard(app: &mut LiveApp, events: Vec<DeskEvent>) {
    let desk = link().map(|l| l.services.routines.desk().clone());
    for event in events {
        if desk
            .as_ref()
            .is_some_and(|desk| ProposalCards::answer_lookup(desk, &event, app.locale))
        {
            continue;
        }
        app.desks.cards.heard(event);
    }
    cloud_check(app, false);
}

// Why: Cloud reachable lets the waiting cards be decided; out of reach, the
// first look arms one more and the last gives up.
pub(super) fn cloud_check(app: &mut LiveApp, last: bool) {
    if !app.desks.cards.cloud_waiting() {
        return;
    }
    let Some(link) = link() else {
        return;
    };
    if link.services.routines.farm().is_ok() {
        app.desks.cards.cloud_ready();
    } else if last {
        app.desks.cards.cloud_gone(link.services.routines.desk());
    } else {
        link.follow_task("cloud wait", async move {
            tokio::time::sleep(CLOUD_WAIT).await;
            link.post(Event::Desks(DesksEvent::CloudDue));
        });
    }
}
