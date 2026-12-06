//! Multi-editing for the live document: who else is here and where their
//! carets are, and the notices each session state draws.
//!
//! Everything here is pure. The session's state machine is core's
//! `systemprompt_drive::collab::session`; the host carries the transport,
//! feeds the session's events and runs its effects, and hands remote
//! awareness and presence to [`CollabRoster`] and [`CollabPresence`]. The
//! views draw what those hold.

mod awareness;
mod bindings;
mod marks;
mod notice;
mod presence;
mod view;
mod words;

pub use awareness::{
    CollabCursor, CollabPeer, CollabPeerKey, CollabPeerState, CollabRoster, CollabThrottle,
    STALE_MS, THROTTLE_MS, TRAILING_MS,
};
pub use bindings::collab_bindings;
pub use marks::{CollabMark, remote_marks};
pub use notice::CollabStatusWords;
pub use presence::{
    CollabEditor, CollabFace, CollabPresence, CollabPresenceEffect, CollabSource, HEARTBEAT_MS,
    REREAD_MS,
};
pub use view::{collab_notice, presence_faces};

use crate::transcript::RowRef;

/// What a press or a key in the live document's collab parts asks the host to
/// do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CollabIntent {
    // Why: the host feeds it to the session as `CollabEvent::RetryNow`.
    RetryNow,
    // Why: the focused face's peer key; the host scrolls to that caret.
    FollowPeer(RowRef),
    // Why: the instance refused the session to this credential; the host
    // opens the person's own sign-in.
    SignIn,
}

/// How a collab view hands an intent to the host's state.
pub type CollabSend<S> = fn(&mut S, CollabIntent);
