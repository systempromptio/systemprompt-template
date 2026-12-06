//! The phone as the host of the Artifacts section.
//!
//! Kept artifacts are read from the conversation's documents, session
//! artifacts are held by reference, and the live side goes through the
//! fork's broker; what it cannot serve is Withheld.
//!
//! A session artifact's body comes with core's mobile snapshot when it fits
//! core's cap and draws inline; without one, the content stays on the
//! computer the chat ran on, so it shows its reference and that reason. Keep
//! and Pin wait on the computer too. An action's tool call is asked in a sheet
//! whose Allow sends exactly the input it showed, and only on a tap.

use std::collections::{HashMap, HashSet};

use systemprompt_artifact_wire::KeptArtifact;
use systemprompt_identifiers::ContextId;
use systemprompt_ui_sections::artifact::{
    ArtifactBody, ArtifactIntent, ArtifactPort, ArtifactRequest, ArtifactState, BodyKind,
    dispatch,
};
use systemprompt_ui_sections::row::RowRef;
use systemprompt_ui_views::docks::PendingArtifactAction;
use systemprompt_ui_views::inline_artifact::ArtifactEdits;

use super::PhoneState;
use crate::platform::HapticKind;

pub mod auto;
mod live;
mod news;
mod port;
pub mod session_body;
pub mod words;

pub use words::ArtifactPhoneSay;

/// What the phone holds to serve the Artifacts section.
#[derive(Default)]
pub struct PhoneArtifacts {
    pub section: ArtifactState,
    // Why: the session artifacts the open conversation's snapshot names.
    pub refs: Vec<ArtifactRefLine>,
    pub edits: ArtifactEdits,
    // Why: the approval sheet's subject; None when no sheet is open.
    pub asking: Option<PendingArtifactAction>,
    pub(crate) kept_for: Option<ContextId>,
    // Why: each kept document's island as last read or written, by document.
    pub(crate) islands: HashMap<String, KeptArtifact>,
    // Why: the island a write in flight sends, and the version it was over.
    pub(crate) pending: HashMap<RowRef, (KeptArtifact, u32)>,
    // Why: where in the transcript each reference first appeared.
    pub(crate) placed: Vec<(RowRef, usize)>,
    // Why: documents refreshed on their own since the conversation opened.
    pub(crate) auto: HashSet<String>,
}

/// One session artifact the conversation names, with the document it was
/// kept as when the listing found one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArtifactRefLine {
    pub id: RowRef,
    pub title: String,
    pub kind: String,
    pub version: u32,
    pub kept: Option<String>,
}

// Why: core names a session artifact's kind by its wire word; a word this
// build does not know reads as text.
#[must_use]
pub fn kind_of(kind: &str) -> BodyKind {
    match kind {
        "table" => BodyKind::Table,
        "list" => BodyKind::List,
        "chart" => BodyKind::Chart,
        "form" => BodyKind::Form,
        "metrics" => BodyKind::Metrics,
        "dashboard" => BodyKind::Dashboard,
        "image" => BodyKind::Image,
        _ => BodyKind::Text,
    }
}

impl std::fmt::Debug for PhoneArtifacts {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PhoneArtifacts")
            .field("section", &self.section)
            .field("refs", &self.refs)
            .field("asking", &self.asking)
            .finish_non_exhaustive()
    }
}

impl ArtifactPort for PhoneState {
    fn artifacts(&mut self) -> &mut ArtifactState {
        &mut self.artifacts.section
    }

    fn request(&mut self, request: ArtifactRequest) {
        port::request(self, request);
    }
}

// Why: a conversation opened with a new context reads its artifacts again.
pub fn enter(s: &mut PhoneState, context: &ContextId) {
    if s.artifacts.kept_for.as_ref() == Some(context) {
        return;
    }
    s.artifacts.kept_for = Some(context.clone());
    s.artifacts.refs.clear();
    s.artifacts.islands.clear();
    s.artifacts.pending.clear();
    s.artifacts.placed.clear();
    s.artifacts.auto.clear();
    s.artifacts.asking = None;
    systemprompt_ui_sections::artifact::enter(s, RowRef(context.to_string()));
}

// Why: a conversation with no context yet (a new chat) holds no artifacts.
pub fn leave(s: &mut PhoneState) {
    if s.artifacts.kept_for.take().is_some() || s.artifacts.section.conversation.is_some() {
        s.artifacts.section.reset(None);
        s.artifacts.islands.clear();
        s.artifacts.pending.clear();
        s.artifacts.placed.clear();
        s.artifacts.asking = None;
    }
}

// Why: the references the snapshot names now, each noted in the section
// so its block shows its head; one already kept keeps its document. `at`
// is the transcript's length now, where a reference first seen is placed.
pub fn hear_refs(s: &mut PhoneState, refs: Vec<ArtifactRefLine>, at: usize) {
    for line in &refs {
        if !s.artifacts.placed.iter().any(|(id, _)| *id == line.id) {
            s.artifacts.placed.push((line.id.clone(), at));
        }
        let kind = kind_of(&line.kind);
        let (id, title) = (line.id.clone(), line.title.clone());
        s.artifacts.section.note(id, title, kind, line.version);
    }
    let kept: Vec<Option<String>> = refs.iter().map(|l| kept_doc(s, &l.id)).collect();
    s.artifacts.refs = refs
        .into_iter()
        .zip(kept)
        .map(|(line, kept)| ArtifactRefLine { kept, ..line })
        .collect();
}

// Why: a session artifact whose body the snapshot carried draws inline; one
// without keeps its reference card and that card's reason.
pub fn hold_bodies(s: &mut PhoneState, bodies: Vec<(RowRef, String, u32, ArtifactBody)>) {
    for (id, title, version, body) in bodies {
        s.artifacts.section.hold(id, title, version, body);
    }
}

pub(crate) fn kept_doc(s: &PhoneState, id: &RowRef) -> Option<String> {
    let art = s.artifacts.section.get(id)?;
    art.look.kept.document().map(str::to_owned)
}

impl PhoneState {
    // Why: a press in an inline block or the full page, handed to the
    // section.
    pub fn artifact_intent(&mut self, intent: ArtifactIntent) {
        dispatch(self, intent);
    }

    pub(crate) const fn artifact_edits(&mut self) -> &mut ArtifactEdits {
        &mut self.artifacts.edits
    }

    // Why: the bar's title on an artifact's page: the section's title, else
    // the reference's.
    #[must_use]
    pub fn artifact_title(&self, id: &str) -> String {
        let row = RowRef(id.to_owned());
        self.artifacts
            .section
            .get(&row)
            .map(|a| a.title.clone())
            .or_else(|| self.artifact_ref(&row).map(|l| l.title.clone()))
            .unwrap_or_default()
    }

    #[must_use]
    pub fn artifact_ref(&self, id: &RowRef) -> Option<&ArtifactRefLine> {
        self.artifacts.refs.iter().find(|line| line.id == *id)
    }

    // Why: the sheet's two buttons. Deny closes it at once; Allow hands the
    // decision to the section, which runs the action only if the sheet still
    // shows it, and never twice while one is sending.
    pub(crate) fn decide_artifact_action(&mut self, allow: bool) {
        let Some(asking) = self.artifacts.asking.as_ref() else {
            return;
        };
        if allow && asking.sending {
            return;
        }
        let (id, action) = (asking.artifact.clone(), asking.action.clone());
        if !allow {
            self.artifacts.asking = None;
            self.platform.haptic(HapticKind::Deny);
        }
        dispatch(self, ArtifactIntent::ActionDecided { id, action, allow });
    }

    // Why: Back, or the sheet pulled down, denies; false when no sheet is open.
    pub(crate) fn artifact_back(&mut self) -> bool {
        if self.artifacts.asking.is_none() {
            return false;
        }
        self.decide_artifact_action(false);
        true
    }
}
