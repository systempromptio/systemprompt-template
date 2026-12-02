//! What the window holds of the working pane:
//!
//! the pane's history, what the person last asked of each side (open, and how
//! wide), which side they opened last, the divider the pointer holds, the open
//! documents' proposals as cards with their load, the open session's artifacts,
//! a draft per form artifact, the binding last sent to the engine and the
//! document whose live channel is followed.
//!
//! The widths and the open flags are saved with the window as a
//! [`WorkRestore`]; a window file from before the pane carries only the
//! details panel's `inspector` flag, which opens the pane.

use std::collections::{HashMap, HashSet};

use serde::{Deserialize, Serialize};
use systemprompt_engine::store::SessionId;
use systemprompt_harness::client::screen::window_restore::SidebarRestore;
use systemprompt_models::work::WorkContext;
use systemprompt_ui_views::artifact::{ArtifactBody, ArtifactView, FormDraft, FormField};
use systemprompt_ui_views::drive::ProposalCard;
use systemprompt_ui_views::frame::work::{
    ColumnDrag, PANE_MAX, PANE_MIN, SIDEBAR_MAX, SIDEBAR_MIN, Side, SideWant, WorkPane,
};

use super::super::Prefs;
use super::super::destinations::drive::DriveProblem;

pub const SIDEBAR_WIDTH: f32 = 280.0;
pub const PANE_WIDTH: f32 = 440.0;

/// Where the read of one document's proposals stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProposalsLoad {
    Loading,
    Ready,
    Failed(DriveProblem),
}

/// One document's proposals as the pane draws them, oldest first, and the
/// ones an Accept all still has to send, in order.
#[derive(Debug, Clone, PartialEq)]
pub struct DocumentProposals {
    pub load: ProposalsLoad,
    pub cards: Vec<ProposalCard>,
    pub queue: Vec<String>,
}

impl Default for DocumentProposals {
    fn default() -> Self {
        Self {
            load: ProposalsLoad::Loading,
            cards: Vec::new(),
            queue: Vec::new(),
        }
    }
}

/// A form artifact's draft, and the fields it was drafted against: a later
/// version whose fields differ drops it.
#[derive(Debug, Clone)]
pub struct Drafted {
    pub fields: Vec<FormField>,
    pub draft: FormDraft,
}

/// The binding last sent to the engine: the session, and what it is bound to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bound {
    pub session: SessionId,
    pub context: Option<WorkContext>,
}

/// The two sides as the window file saves them.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct WorkRestore {
    pub sidebar_width: f32,
    pub sidebar_open: bool,
    pub pane_width: f32,
    pub pane_open: bool,
}

impl Default for WorkRestore {
    fn default() -> Self {
        Self {
            sidebar_width: SIDEBAR_WIDTH,
            sidebar_open: true,
            pane_width: PANE_WIDTH,
            pane_open: false,
        }
    }
}

#[derive(Debug, Clone)]
pub struct WorkState {
    pub pane: WorkPane,
    pub sidebar: SideWant,
    pub side: SideWant,
    pub last_opened: Side,
    // Why: the divider the pointer holds, so a column follows a drag
    // between frames; the widths change only on its release.
    pub columns: ColumnDrag,
    pub proposals: HashMap<String, DocumentProposals>,
    pub artifacts: HashMap<String, ArtifactView>,
    pub drafts: HashMap<String, Drafted>,
    pub watching: Option<String>,
    // Why: Clear on the subject chip unbinds the conversation while the
    // subject stays shown; moving the pane binds again.
    pub cleared: bool,
    pub sent: Option<Bound>,
    // Why: the session whose artifacts are held.
    pub artifacts_for: Option<SessionId>,
    // Why: the edit receipts already acted on, by their call, so a part
    // the store reports again does not reopen the document.
    pub receipts: HashSet<String>,
    // Why: whether the window had focus at the last poll, so a return from
    // the browser (where a proposal is reviewed) re-reads the proposals.
    pub focused: bool,
}

impl Default for WorkState {
    fn default() -> Self {
        Self::from_restore(WorkRestore::default())
    }
}

#[must_use]
pub const fn sidebar_width(width: f32) -> f32 {
    if width.is_finite() {
        width.round().clamp(SIDEBAR_MIN, SIDEBAR_MAX)
    } else {
        SIDEBAR_WIDTH
    }
}

#[must_use]
pub const fn pane_width(width: f32) -> f32 {
    if width.is_finite() {
        width.round().clamp(PANE_MIN, PANE_MAX)
    } else {
        PANE_WIDTH
    }
}

impl WorkState {
    #[must_use]
    pub fn from_restore(saved: WorkRestore) -> Self {
        Self {
            pane: WorkPane::new(),
            sidebar: SideWant {
                open: saved.sidebar_open,
                width: sidebar_width(saved.sidebar_width),
            },
            side: SideWant {
                open: saved.pane_open,
                width: pane_width(saved.pane_width),
            },
            last_opened: if saved.pane_open {
                Side::Pane
            } else {
                Side::Sidebar
            },
            columns: ColumnDrag::default(),
            proposals: HashMap::new(),
            artifacts: HashMap::new(),
            drafts: HashMap::new(),
            watching: None,
            cleared: false,
            sent: None,
            artifacts_for: None,
            receipts: HashSet::new(),
            focused: true,
        }
    }

    // Why: a window file from before the pane has no `work`: its sidebar is
    // core's window restore and its details panel, saved as `inspector`,
    // becomes the pane.
    #[must_use]
    pub fn restore(prefs: &Prefs) -> Self {
        if let Some(saved) = prefs.work {
            return Self::from_restore(saved);
        }
        let sidebar = prefs.window.as_ref().map(|w| &w.sidebar);
        Self::from_restore(legacy(sidebar, prefs.inspector))
    }

    #[must_use]
    pub const fn save(&self) -> WorkRestore {
        WorkRestore {
            sidebar_width: self.sidebar.width,
            sidebar_open: self.sidebar.open,
            pane_width: self.side.width,
            pane_open: self.side.open,
        }
    }

    // Why: the draft a form artifact is filled in with, made on first use;
    // what the pane's form lends itself each frame.
    pub fn draft_mut(&mut self, artifact: &str) -> &mut FormDraft {
        let fields = self
            .artifacts
            .get(artifact)
            .map(form_fields)
            .unwrap_or_default();
        &mut self
            .drafts
            .entry(artifact.to_owned())
            .or_insert_with(|| Drafted {
                fields,
                draft: FormDraft::default(),
            })
            .draft
    }

    // Why: holds an artifact's latest version; a form whose fields changed
    // drops the draft made against the old ones.
    pub fn hold(&mut self, view: ArtifactView) {
        let fields = form_fields(&view);
        if self
            .drafts
            .get(&view.id)
            .is_some_and(|d| d.fields != fields)
        {
            self.drafts.remove(&view.id);
        }
        self.artifacts.insert(view.id.clone(), view);
    }

    pub fn forget(&mut self, artifact: &str) {
        self.artifacts.remove(artifact);
        self.drafts.remove(artifact);
    }
}

#[must_use]
pub fn form_fields(view: &ArtifactView) -> Vec<FormField> {
    match &view.body {
        ArtifactBody::Form { fields, .. } => fields.clone(),
        _ => Vec::new(),
    }
}

#[must_use]
pub fn legacy(sidebar: Option<&SidebarRestore>, inspector: bool) -> WorkRestore {
    let base = WorkRestore::default();
    WorkRestore {
        sidebar_width: sidebar.map_or(base.sidebar_width, |s| s.width),
        sidebar_open: sidebar.is_none_or(|s| s.open),
        pane_open: inspector,
        ..base
    }
}
