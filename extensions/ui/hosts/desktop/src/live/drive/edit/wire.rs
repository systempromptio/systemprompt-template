//! The Drive client's collab answers read as what the session takes.

use systemprompt_device::client::ClientError;
use systemprompt_drive::DriveError;
use systemprompt_drive::client::{CollabLiveEvent, CollabRefusal};
use systemprompt_drive::collab::session::{
    CollabAccess, CollabLiveSignal, CollabPushRefusal, PresenceMode,
};
use systemprompt_models::documents::{AccessLevel, AwarenessMode, DocumentAwarenessEvent};
use systemprompt_ui_views::editor::collab::{CollabCursor, CollabPeerKey, CollabPeerState};

use super::{JoinRefusal, PushFailure, SectionProblem};
use systemprompt_ui_sections::scheduled::InstanceFault;

pub(crate) const fn level(level: AccessLevel) -> CollabAccess {
    match level {
        AccessLevel::View => CollabAccess::View,
        AccessLevel::Comment => CollabAccess::Comment,
        AccessLevel::Edit => CollabAccess::Edit,
        AccessLevel::Share => CollabAccess::Share,
        AccessLevel::Own => CollabAccess::Own,
    }
}

const fn unreachable(refusal: &CollabRefusal) -> bool {
    matches!(
        refusal,
        CollabRefusal::Drive(DriveError::Client(ClientError::Unreachable { .. }))
    )
}

pub(super) const fn join_refusal(refusal: &CollabRefusal) -> JoinRefusal {
    match refusal {
        CollabRefusal::Revoked { .. } | CollabRefusal::Drive(DriveError::Forbidden { .. }) => {
            JoinRefusal::Forbidden
        },
        other if unreachable(other) => JoinRefusal::Unreachable,
        _ => JoinRefusal::Failed,
    }
}

pub(super) const fn leave_problem(refusal: &CollabRefusal) -> SectionProblem {
    SectionProblem::Instance(match refusal {
        CollabRefusal::Revoked { .. } | CollabRefusal::Drive(DriveError::Forbidden { .. }) => {
            InstanceFault::Forbidden
        },
        other if unreachable(other) => InstanceFault::Network,
        _ => InstanceFault::Answer(None),
    })
}

pub(super) fn push_failure(refusal: &CollabRefusal) -> PushFailure {
    let refused = match refusal {
        CollabRefusal::Contended { retry_after, .. } => CollabPushRefusal::Contended {
            retry_after_ms: u64::try_from(retry_after.as_millis()).ok(),
        },
        CollabRefusal::Rejoin { .. } => CollabPushRefusal::Rejoin,
        CollabRefusal::Rejected { .. } => CollabPushRefusal::Rejected,
        CollabRefusal::Revoked { .. } => CollabPushRefusal::Revoked,
        other if unreachable(other) => return PushFailure::Unreachable,
        CollabRefusal::Garbled { .. } | CollabRefusal::Drive(_) => CollabPushRefusal::Failed,
    };
    PushFailure::Refused(refused)
}

// Why: awareness is the roster's, not the session's; it answers none.
pub(crate) fn signal(event: CollabLiveEvent) -> Option<CollabLiveSignal> {
    Some(match event {
        CollabLiveEvent::Ready { .. } => CollabLiveSignal::Opened,
        CollabLiveEvent::Update {
            session,
            seq,
            update,
            ..
        } => CollabLiveSignal::Update {
            session,
            seq,
            update,
        },
        CollabLiveEvent::Resync(_) => CollabLiveSignal::Resync,
        CollabLiveEvent::Revoked => CollabLiveSignal::Revoked,
        CollabLiveEvent::Awareness(_) => return None,
    })
}

const fn mode(mode: AwarenessMode) -> PresenceMode {
    match mode {
        AwarenessMode::Editing => PresenceMode::Editing,
        AwarenessMode::Commenting => PresenceMode::Commenting,
        AwarenessMode::Viewing | AwarenessMode::Presenting => PresenceMode::Viewing,
    }
}

pub(super) fn peer(event: DocumentAwarenessEvent) -> (CollabPeerKey, CollabPeerState) {
    let state = event.state;
    let key = CollabPeerKey {
        user: event.user_id,
        agent: state.agent,
    };
    let peer = CollabPeerState {
        name: event.display_name,
        mode: mode(state.mode),
        cursor: state.cursor.map(|c| CollabCursor {
            block: c.block,
            anchor: c.anchor,
            head: c.head,
        }),
    };
    (key, peer)
}
