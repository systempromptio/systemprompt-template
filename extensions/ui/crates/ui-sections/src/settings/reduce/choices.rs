//! A choice as it is made: drawn at once under a ticket, with what to put
//! back should the host refuse it, and handed to the host to keep.

use super::super::intent::Change;
use super::super::port::{SettingsPort, SettingsRequest};
use super::super::state::{PendingChoice, SettingsState};

fn swap<T>(slot: Option<&mut T>, value: T) -> Option<T> {
    slot.map(|held| std::mem::replace(held, value))
}

// Why: the choice takes its place in the state and the one it replaced
// comes back as the same shape; none when the page's facts are not read
// yet, so there is nothing to change.
pub(super) fn apply(s: &mut SettingsState, change: Change) -> Option<Change> {
    match change {
        Change::Scheme(v) => swap(s.look.ready_mut().map(|l| &mut l.scheme), v).map(Change::Scheme),
        Change::Theme(v) => swap(s.look.ready_mut().map(|l| &mut l.theme), v).map(Change::Theme),
        Change::Text(v) => swap(s.look.ready_mut().map(|l| &mut l.text), v).map(Change::Text),
        Change::Motion(v) => swap(s.look.ready_mut().map(|l| &mut l.motion), v).map(Change::Motion),
        Change::Language(v) => {
            let old = swap(s.look.ready_mut().map(|l| &mut l.language), v)?;
            s.locale = v;
            Some(Change::Language(old))
        },
        Change::Model(v) => {
            swap(s.models.ready_mut().map(|m| &mut m.default), v).map(Change::Model)
        },
        Change::Agent(v) => {
            swap(s.agents.ready_mut().map(|a| &mut a.default), v).map(Change::Agent)
        },
        Change::Push(v) => swap(s.push.ready_mut().map(|p| &mut p.on), v).map(Change::Push),
        Change::Category(kind, on) => {
            let push = s.push.ready_mut()?;
            let slot = push.categories.iter_mut().find(|(k, _)| *k == kind)?;
            Some(Change::Category(kind, std::mem::replace(&mut slot.1, on)))
        },
        Change::Approval(v) => {
            let held = s.policy.ready_mut()?.approval.as_mut();
            swap(held, v).map(Change::Approval)
        },
    }
}

// Why: a choice equal to the one held asks nothing of the host.
pub(super) fn set<P: SettingsPort>(port: &mut P, change: Change) {
    let s = port.settings();
    let Some(undo) = apply(s, change.clone()) else {
        return;
    };
    if undo == change {
        return;
    }
    let ticket = s.ticket();
    s.pending.push(PendingChoice { ticket, undo });
    port.request(SettingsRequest::Keep { ticket, change });
}
