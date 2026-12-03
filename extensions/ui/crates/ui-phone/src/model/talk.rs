//! Home and sign-in.

use super::ListPhase;
use crate::route::Destination;

/// A chip on home, built from an admitted feature.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Suggestion {
    pub destination: Destination,
    pub label: String,
    pub count: u32,
}

/// Home: the empty conversation with suggestions.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct HomeModel {
    pub greeting: String,
    pub suggestions: Vec<Suggestion>,
    pub phase: ListPhase,
}

/// The step of the one sign-in card.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SignInStage {
    // Why: a live phone's first frames, before the client says whether it
    // holds a session: the launch page, never a form.
    Launching,
    Address {
        checking: bool,
        problem: Option<String>,
    },
    Managed {
        address: String,
        checking: bool,
        problem: Option<String>,
    },
    Options {
        instance: String,
        browser: bool,
        pairing: bool,
    },
    Browser {
        instance: String,
    },
    Restoring {
        instance: String,
    },
    Pairing {
        checking: bool,
        problem: Option<String>,
    },
    Update {
        floor: String,
        running: String,
        update: Option<String>,
    },
    Trust {
        offered: String,
        pinned: Option<String>,
    },
    Problem(SignInProblem),
    Syncing,
    SyncFailed {
        cause: String,
    },
    Unavailable {
        cause: String,
    },
    Lapsed {
        instance: String,
        address: String,
    },
}

/// A refusal that is its own step: nothing on the address field fixes it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SignInProblem {
    CleartextRefused { address: String },
    CertificateRefused { address: String },
    Incompatible { missing: Vec<String> },
    Denied { instance: String },
}

impl Default for SignInStage {
    fn default() -> Self {
        Self::Address {
            checking: false,
            problem: None,
        }
    }
}

impl SignInStage {
    #[must_use]
    pub const fn id(&self) -> &'static str {
        match self {
            Self::Launching => "launching",
            Self::Address { .. } => "address",
            Self::Managed { .. } => "managed",
            Self::Options { .. } => "options",
            Self::Browser { .. } => "browser",
            Self::Restoring { .. } => "restoring",
            Self::Pairing { .. } => "pairing",
            Self::Update { .. } => "update",
            Self::Trust { .. } => "trust",
            Self::Problem(_) => "problem",
            Self::Syncing => "syncing",
            Self::SyncFailed { .. } => "sync-failed",
            Self::Unavailable { .. } => "unavailable",
            Self::Lapsed { .. } => "lapsed",
        }
    }
}

/// Where the pairing step's camera stands: not in use, its reason shown
/// before the system asks, scanning, or refused by the person.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Camera {
    #[default]
    Off,
    Rationale,
    Scanning,
    Denied,
}
