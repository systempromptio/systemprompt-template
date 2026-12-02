//! The notices that hold the composer's place: the session's sign-in has
//! expired, the instance is out of reach, or the last send failed. Each
//! kind is held once; setting it again replaces it.

/// Which notice, for setting and clearing one by its kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum NoticeKind {
    SignInExpired,
    Offline,
    SendFailed,
}

/// Where an action a notice sent stands: none sent, or a retry in flight.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Attempt {
    #[default]
    Idle,
    Retrying,
}

/// A send the instance refused: why, and whether a retry is in flight.
/// The draft stays in the composer's state, so Edit draft finds it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SendFailure {
    pub cause: String,
    pub attempt: Attempt,
}

impl SendFailure {
    #[must_use]
    pub fn new(cause: impl Into<String>) -> Self {
        Self {
            cause: cause.into(),
            attempt: Attempt::Idle,
        }
    }
}

/// A notice in the composer's place. `Offline` carries when the shown
/// content was saved (if it was) and how many actions wait to send;
/// `SignInExpired` names the instance to sign in to again where known.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DockNotice {
    SignInExpired {
        instance: Option<String>,
    },
    Offline {
        saved_at_ms: Option<i64>,
        queued: usize,
        attempt: Attempt,
    },
    SendFailed(SendFailure),
}

impl DockNotice {
    #[must_use]
    pub const fn kind(&self) -> NoticeKind {
        match self {
            Self::SignInExpired { .. } => NoticeKind::SignInExpired,
            Self::Offline { .. } => NoticeKind::Offline,
            Self::SendFailed(_) => NoticeKind::SendFailed,
        }
    }

    #[must_use]
    pub const fn attempt(&self) -> Attempt {
        match self {
            Self::SignInExpired { .. } => Attempt::Idle,
            Self::Offline { attempt, .. } | Self::SendFailed(SendFailure { attempt, .. }) => {
                *attempt
            },
        }
    }

    // Why: a notice's retry is drawn in flight until the host reports back;
    // a sign-in notice has no retry of its own.
    pub(super) fn retry(&mut self) -> bool {
        let slot = match self {
            Self::SignInExpired { .. } => return false,
            Self::Offline { attempt, .. } | Self::SendFailed(SendFailure { attempt, .. }) => {
                attempt
            },
        };
        if *slot == Attempt::Retrying {
            return false;
        }
        *slot = Attempt::Retrying;
        true
    }

    pub(super) const fn settle_retry(&mut self) {
        if let Self::Offline { attempt, .. } | Self::SendFailed(SendFailure { attempt, .. }) = self
        {
            *attempt = Attempt::Idle;
        }
    }
}

impl NoticeKind {
    // Why: the notice's stable id, a RowRef and an element key alike.
    #[must_use]
    pub const fn id(self) -> &'static str {
        match self {
            Self::SignInExpired => "notice-sign-in",
            Self::Offline => "notice-offline",
            Self::SendFailed => "notice-send-failed",
        }
    }
}
