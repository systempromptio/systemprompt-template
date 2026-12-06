//! A kept artifact and its live side.
//!
//! The Drive document a session artifact was kept as, and
//! its live side (a binding read through the live-page broker, the
//! connector's consent, the actions it offers). Pure data; the host reads,
//! writes and refreshes, and the clock that ages a stamp lives there.

use std::collections::hash_map::DefaultHasher;
use std::hash::Hash;

use super::body::ArtifactBody;
use super::problem::ArtifactProblem;
use super::state::{Artifact, ArtifactState};
use super::words::ArtifactSay;
use crate::row::RowRef;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct KeptRef {
    pub document: String,
    pub revision: Option<String>,
    pub folder: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub enum KeepPhase {
    #[default]
    Unkept,
    Keeping,
    Kept(KeptRef),
    Failed(ArtifactProblem),
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct LiveSource {
    pub server: String,
    pub server_name: String,
    pub tools: Vec<String>,
    pub declared: Declared,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Declared {
    #[default]
    Unknown,
    Proposed,
    Declaring,
    Confirmed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Consent {
    #[default]
    Unknown,
    Asking,
    Granted,
    Denied,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ActionKind {
    Tool {
        server: String,
        server_name: String,
        tool: String,
        summary: Vec<(String, String)>,
        // Why: the exact input as JSON text, the one the dock row shows and
        // the host sends.
        input: String,
    },
    Prompt {
        text: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct LiveAction {
    pub id: String,
    pub label: String,
    pub kind: ActionKind,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Stamp {
    pub at_ms: i64,
    pub shown: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Freshness {
    #[default]
    Never,
    Fresh,
    Stale,
    Refreshing,
    Failed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LiveRefusal {
    Reauth,
    NeedsReauth,
    NotConnected,
    BlockedByPolicy,
    ApprovalRequired,
    ToolError,
    Unavailable,
    NotDeclared,
    NotWriter,
    Conflict,
    TooLarge,
    Invalid,
    Offline,
    Failed,
    Withheld,
    NotInManifest,
    NoContext,
}

impl LiveRefusal {
    #[must_use]
    pub const fn say(self) -> ArtifactSay {
        match self {
            Self::Reauth => ArtifactSay::LiveReauth,
            Self::NeedsReauth => ArtifactSay::LiveNeedsReauth,
            Self::NotConnected => ArtifactSay::LiveNotConnected,
            Self::BlockedByPolicy => ArtifactSay::LiveBlocked,
            Self::ApprovalRequired => ArtifactSay::LiveApproval,
            Self::ToolError => ArtifactSay::LiveToolError,
            Self::Unavailable => ArtifactSay::LiveUnavailable,
            Self::NotDeclared => ArtifactSay::LiveNotDeclared,
            Self::NotWriter => ArtifactSay::LiveNotWriter,
            Self::Conflict => ArtifactSay::LiveConflict,
            Self::TooLarge => ArtifactSay::LiveTooLarge,
            Self::Invalid => ArtifactSay::LiveInvalid,
            Self::Offline => ArtifactSay::LiveOffline,
            Self::Failed => ArtifactSay::LiveFailed,
            Self::Withheld => ArtifactSay::LiveWithheld,
            Self::NotInManifest => ArtifactSay::LiveNotInManifest,
            Self::NoContext => ArtifactSay::LiveNoContext,
        }
    }

    #[must_use]
    pub const fn next(self) -> ArtifactSay {
        match self {
            Self::Reauth => ArtifactSay::LiveReauthNext,
            Self::NeedsReauth => ArtifactSay::LiveNeedsReauthNext,
            Self::NotConnected => ArtifactSay::LiveNotConnectedNext,
            Self::BlockedByPolicy => ArtifactSay::LiveBlockedNext,
            Self::ApprovalRequired => ArtifactSay::LiveApprovalNext,
            Self::ToolError => ArtifactSay::LiveToolErrorNext,
            Self::Unavailable => ArtifactSay::LiveUnavailableNext,
            Self::NotDeclared => ArtifactSay::LiveNotDeclaredNext,
            Self::NotWriter => ArtifactSay::LiveNotWriterNext,
            Self::Conflict => ArtifactSay::LiveConflictNext,
            Self::TooLarge => ArtifactSay::LiveTooLargeNext,
            Self::Invalid => ArtifactSay::LiveInvalidNext,
            Self::Offline => ArtifactSay::LiveOfflineNext,
            Self::Failed => ArtifactSay::LiveFailedNext,
            Self::Withheld => ArtifactSay::LiveWithheldNext,
            Self::NotInManifest => ArtifactSay::LiveNotInManifestNext,
            Self::NoContext => ArtifactSay::LiveNoContextNext,
        }
    }
}

// Why: wanted is a Refresh pressed before the connector was allowed; the
// granted consent then carries it out.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Live {
    pub source: Option<LiveSource>,
    pub consent: Consent,
    pub fresh: Freshness,
    pub stamp: Option<Stamp>,
    pub actions: Vec<LiveAction>,
    pub asking: Option<String>,
    pub running: Option<String>,
    pub missing: Vec<String>,
    pub refused: Option<LiveRefusal>,
    pub wanted: bool,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Kept {
    pub phase: KeepPhase,
    pub pinned: bool,
    pub live: Live,
}

#[derive(Debug, Clone, PartialEq)]
pub struct KeptItem {
    pub id: RowRef,
    pub title: String,
    pub body: ArtifactBody,
    pub kept: KeptRef,
    pub pinned: bool,
    pub source: Option<LiveSource>,
    pub actions: Vec<LiveAction>,
    pub stamp: Option<Stamp>,
}

impl Kept {
    #[must_use]
    pub const fn document(&self) -> Option<&str> {
        match &self.phase {
            KeepPhase::Kept(kept) => Some(kept.document.as_str()),
            _ => None,
        }
    }

    #[must_use]
    pub const fn bound(&self) -> bool {
        self.live.source.is_some()
    }
}

impl ArtifactState {
    // Why: a kept copy of a row this chat holds attaches to it; any other
    // document becomes a row of its own. A bound row shows the kept body.
    pub fn hold_kept(&mut self, item: KeptItem) {
        let KeptItem {
            id,
            title,
            body,
            kept,
            pinned,
            source,
            actions,
            stamp,
        } = item;
        let bound = source.is_some();
        match self.items.get_mut(&id) {
            Some(held) => {
                if held.body.is_none() || bound {
                    held.kind = body.kind();
                    held.body = Some(body);
                }
            },
            None => self.hold(id.clone(), title, 1, body),
        }
        let Some(art) = self.items.get_mut(&id) else {
            return;
        };
        let live = &mut art.look.kept.live;
        live.fresh = if stamp.is_some() {
            Freshness::Stale
        } else {
            live.fresh
        };
        live.stamp = stamp.or_else(|| live.stamp.take());
        live.source = source;
        live.actions = actions;
        art.look.kept.phase = KeepPhase::Kept(kept);
        art.look.kept.pinned = pinned;
    }

    #[must_use]
    pub fn pinned_first(&self) -> Vec<&Artifact> {
        let mut all: Vec<&Artifact> = self.ordered().collect();
        all.sort_by_key(|art| !art.look.kept.pinned);
        all
    }
}

pub(crate) fn hash_kept(kept: &Kept, hasher: &mut DefaultHasher) {
    kept.phase.hash(hasher);
    kept.pinned.hash(hasher);
    let live = &kept.live;
    live.source.hash(hasher);
    live.consent.hash(hasher);
    live.fresh.hash(hasher);
    live.stamp.hash(hasher);
    live.actions.hash(hasher);
    live.asking.hash(hasher);
    live.running.hash(hasher);
    live.missing.hash(hasher);
    live.refused.hash(hasher);
    live.wanted.hash(hasher);
}
