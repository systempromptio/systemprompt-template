//! What the Inbox destination does beside drawing it: the library's state
//! put in the shell with what the destination was doing kept, a notification
//! opened by its id and resolved by the library (then led on to the page it
//! names, marked read), this device's push token asked for once the person
//! allows notifications and registered with the inbox when it is issued, and
//! every press of the inbox page turned into an ask of the host.

use std::time::SystemTime;

use chrono::{DateTime, Utc};
use systemprompt_mobile::{InboxSnapshot, PushProvider, PushState, ResolutionOutcome};
use systemprompt_screens::governance::ago;

use super::inbox::{
    ID, InboxAsk, InboxSlot, Lead, cause, model, opened_by, opening_route, waiting,
};
use super::{HostAction, PhoneShell, Platform, PushPermission, destinations};
use crate::notifications::{
    InboxModel, NotificationIntent, NotificationOpening as Opening, PushBanner,
};
use crate::transcript::RowRef;

fn slot(shell: &PhoneShell) -> Option<&InboxSlot> {
    shell.slots.get::<InboxSlot>(ID)
}

fn slot_mut(shell: &mut PhoneShell) -> Option<&mut InboxSlot> {
    shell.slots.get_mut::<InboxSlot>(ID)
}

fn opened(shell: &PhoneShell) -> Option<RowRef> {
    shell.stack.top().and_then(opened_by)
}

fn ask(shell: &mut PhoneShell, inbox: InboxAsk) {
    shell.ask(HostAction::Inbox(inbox));
}

/// Puts the library's latest inbox state in the shell, keeping what the
/// destination was doing, then leads a resolved notification on and asks
/// for this device's push token once it may.
pub fn receive(shell: &mut PhoneShell, snapshot: InboxSnapshot, now: SystemTime) {
    let mut next = InboxSlot::new(snapshot, now);
    if let Some(held) = slot(shell) {
        next.opening.clone_from(&held.opening);
        next.token_asked = held.token_asked;
    }
    shell.slots.put(ID, next);
    settle(shell);
    ask_token(shell);
}

/// Run every frame: asks the library to resolve the notification the top
/// route opens by its id, once, and lets go of one the person left.
pub fn follow(shell: &mut PhoneShell) {
    let top = opened(shell);
    let Some(held) = slot_mut(shell) else {
        return;
    };
    if held.opening == top {
        return;
    }
    let left = std::mem::replace(&mut held.opening, top.clone());
    if let Some(left) = left {
        ask(shell, InboxAsk::ClearResolution(left));
    }
    if let Some(id) = top {
        ask(shell, InboxAsk::Resolve(id));
    }
}

/// Registers the token the provider just issued with the inbox, unless
/// this device is registered or registering already.
pub fn token_issued(shell: &mut PhoneShell) {
    let Some(Some(token)) = shell.platform.push_token.clone() else {
        return;
    };
    let busy = slot(shell).is_none_or(|held| {
        matches!(
            held.snapshot.push,
            PushState::Registered { .. } | PushState::Registering
        )
    });
    if !busy {
        ask(shell, InboxAsk::RegisterPush(token));
    }
}

/// The person's answer about notifications changed: with them allowed and
/// this device not registered, its token is asked for once.
pub fn permission_changed(shell: &mut PhoneShell) {
    ask_token(shell);
}

fn ask_token(shell: &mut PhoneShell) {
    let platform = &shell.platform;
    if platform.push_permission != Some(PushPermission::Granted) || platform.push_token.is_some() {
        return;
    }
    let Some(held) = slot_mut(shell) else {
        return;
    };
    if held.token_asked || !matches!(held.snapshot.push, PushState::Unregistered) {
        return;
    }
    held.token_asked = true;
    shell.ask(HostAction::RequestPushToken);
}

// Why: a resolve that leads to an admitted page opens it in the opening
// page's place, marks the notification read and clears the resolution; one
// that does not stays on the opening page, which says why.
fn settle(shell: &mut PhoneShell) {
    let Some(id) = opened(shell) else {
        return;
    };
    let found = slot(shell).and_then(|held| {
        let resolved = held.snapshot.resolved.as_ref()?;
        let ResolutionOutcome::Leads { destination } = &resolved.outcome else {
            return None;
        };
        if resolved.notification.as_str() != id.as_str() {
            return None;
        }
        let lead = Lead::of(destination)?;
        let unread = held
            .snapshot
            .notifications
            .iter()
            .any(|n| n.id.as_str() == id.as_str() && n.read_at.is_none());
        Some((lead, unread))
    });
    let Some((lead, unread)) = found else {
        return;
    };
    let route = lead.route();
    if destinations::find(&shell.session.admitted, &route.destination).is_none() {
        return;
    }
    if let Some(held) = slot_mut(shell) {
        held.opening = None;
    }
    if unread {
        ask(shell, InboxAsk::MarkRead(id.clone()));
    }
    ask(shell, InboxAsk::ClearResolution(id));
    shell.stack.pop();
    if lead != Lead::Feed {
        shell.open(route);
    }
}

fn opening(shell: &PhoneShell, held: &InboxSlot) -> Option<Opening> {
    let id = opened(shell)?;
    let outcome = held
        .snapshot
        .resolved
        .as_ref()
        .filter(|resolved| resolved.notification.as_str() == id.as_str())
        .map(|resolved| &resolved.outcome);
    Some(match outcome {
        None => Opening::Resolving,
        Some(ResolutionOutcome::Failed { fault }) => Opening::Failed {
            cause: cause(fault).to_owned(),
        },
        Some(ResolutionOutcome::Leads { destination }) => match Lead::of(destination) {
            None => Opening::Unknown,
            Some(lead) => {
                let route = lead.route();
                if destinations::find(&shell.session.admitted, &route.destination).is_some() {
                    Opening::Resolving
                } else {
                    Opening::Unavailable {
                        destination: lead.words().to_owned(),
                    }
                }
            },
        },
    })
}

const fn provider(provider: &PushProvider) -> &'static str {
    match provider {
        PushProvider::Fcm => "Firebase Cloud Messaging",
        PushProvider::Apns => "Apple Push Notification service",
    }
}

// Why: the permission comes first, as the system asks it; past it, where
// the library says the token stands. A host that never reports the
// permission has no push, and the feed draws no line for it.
fn banner(push: &PushState, platform: &Platform, now: SystemTime) -> Option<PushBanner> {
    let can_register = !matches!(platform.push_token, Some(None));
    Some(match platform.push_permission? {
        PushPermission::NotAsked => PushBanner::Ask,
        PushPermission::Denied => PushBanner::Denied,
        PushPermission::Granted => match push {
            PushState::Unregistered if can_register => PushBanner::Ready,
            PushState::Unregistered => PushBanner::Unavailable,
            PushState::Registering => PushBanner::Registering,
            PushState::Registered { registration } => PushBanner::Registered {
                provider: provider(&registration.provider).to_owned(),
                ago: ago(registration.registered_at, DateTime::<Utc>::from(now)),
            },
            PushState::Refused { .. } => PushBanner::Refused,
            PushState::Revoked => PushBanner::Revoked { can_register },
            PushState::Failed { fault } => PushBanner::Failed {
                cause: cause(fault).to_owned(),
                can_register,
            },
        },
    })
}

/// The whole inbox page: the feed read from the held snapshot, with the
/// push line and the notification being opened read against the shell.
#[must_use]
pub fn page_model(shell: &PhoneShell) -> InboxModel {
    let Some(held) = slot(shell) else {
        return InboxModel {
            opening: opened(shell).map(|_| Opening::Resolving),
            ..waiting()
        };
    };
    InboxModel {
        push: banner(&held.snapshot.push, &shell.platform, held.at),
        opening: opening(shell, held),
        ..model(&held.snapshot, held.at)
    }
}

/// Where the inbox page's presses go.
pub fn dispatch(shell: &mut PhoneShell, intent: NotificationIntent) {
    match intent {
        NotificationIntent::Open(row) => shell.open(opening_route(&row)),
        NotificationIntent::MarkRead(row) => ask(shell, InboxAsk::MarkRead(row)),
        NotificationIntent::MarkAllRead => ask(shell, InboxAsk::MarkAllRead),
        NotificationIntent::Refresh => ask(shell, InboxAsk::Refresh),
        NotificationIntent::LoadMore => ask(shell, InboxAsk::NextPage),
        // Why: the one access the inbox can ask the phone for is push.
        NotificationIntent::AskForAccess => shell.ask(HostAction::RequestPushToken),
        NotificationIntent::AllowPush => shell.ask(HostAction::RequestPushPermission),
        NotificationIntent::OpenPushSettings => shell.ask(HostAction::OpenNotificationSettings),
        NotificationIntent::RegisterPush => match shell.platform.push_token.clone() {
            Some(Some(token)) => ask(shell, InboxAsk::RegisterPush(token)),
            _ => shell.ask(HostAction::RequestPushToken),
        },
        NotificationIntent::RevokePush => ask(shell, InboxAsk::RevokePush),
        NotificationIntent::RetryMark => ask(shell, InboxAsk::RetryMark),
        NotificationIntent::RetryOpening => {
            if let Some(id) = opened(shell) {
                ask(shell, InboxAsk::Resolve(id));
            }
        },
        // Why: Back from the opening page lands on the feed; `follow`
        // clears the resolution of the notification left.
        NotificationIntent::CloseOpening => {
            shell.stack.pop();
        },
    }
}
