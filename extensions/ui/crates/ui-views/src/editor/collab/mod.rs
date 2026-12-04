//! Multi-editing for the live document: the session's state machine, who
//! else is here and where their carets are, and the notices each state draws.
//!
//! Everything here is pure. The host carries the transport: it feeds
//! [`CollabEvent`]s to a [`CollabSession`], runs the [`CollabEffect`]s that
//! come out, and hands remote awareness and presence to [`CollabRoster`] and
//! [`CollabPresence`]. The views draw what those hold.

mod access;
mod awareness;
mod bindings;
mod marks;
mod notice;
mod presence;
mod session;
mod view;
mod words;

pub use access::{CollabAccess, CollabMode, PresenceMode};
pub use awareness::{
    CollabCursor, CollabPeer, CollabPeerKey, CollabPeerState, CollabRoster, CollabThrottle,
    STALE_MS, THROTTLE_MS, TRAILING_MS,
};
pub use bindings::collab_bindings;
pub use marks::{CollabMark, remote_marks};
pub use notice::CollabNotice;
pub use presence::{
    CollabEditor, CollabFace, CollabPresence, CollabPresenceEffect, CollabSource, HEARTBEAT_MS,
    REREAD_MS,
};
pub use session::{
    CollabEffect, CollabEvent, CollabJoinAnswer, CollabLink, CollabLiveSignal, CollabPushRefusal,
    CollabSession, FIRST_BACKOFF_MS, FLUSH_MS, MAX_BACKOFF_MS, RETRY_MS, backoff,
};
pub use view::{caret_tags, collab_notice, presence_faces, with_remote_marks};

use crate::transcript::RowRef;

/// What a press or a key in the live document's collab parts asks the host to
/// do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CollabIntent {
    // Why: the host feeds it to the session as [`CollabEvent::RetryNow`].
    RetryNow,
    // Why: the focused face's peer key; the host scrolls to that caret.
    FollowPeer(RowRef),
    // Why: the instance refused the session to this credential; the host
    // opens the person's own sign-in.
    SignIn,
}

/// How a collab view hands an intent to the host's state.
pub type CollabSend<S> = fn(&mut S, CollabIntent);
