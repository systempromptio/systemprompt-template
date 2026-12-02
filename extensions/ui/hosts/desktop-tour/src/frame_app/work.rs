//! The working pane's state in the fixture host:
//!
//! what each side was last asked to be (open, and how wide), which side opened
//! last, the divider the pointer holds, the pane's history, and the fixture's
//! Drive, document proposals and artifacts the pane draws, with the form last
//! submitted.
//!
//! [`apply_w`] changes it from a [`WorkIntent`] as the live host would.

use std::collections::BTreeMap;

use systemprompt_ui_views::artifact::{ArtifactIntent, ArtifactView, FormDraft, FormSubmission};
use systemprompt_ui_views::components::theme::rune::TextEdit;
use systemprompt_ui_views::drive::{
    DriveIntent, DrivePage, DrivePreview, ProposalCard, ProposalState,
};
use systemprompt_ui_views::frame::work::{
    ColumnDrag, DestinationView, PANE_DEFAULT, PANE_MAX, PANE_MIN, SIDEBAR_MAX, SIDEBAR_MIN, Side,
    SideWant, WorkIntent, WorkPane, WorkSubject,
};

use super::FrameApp;

pub const SIDEBAR_WIDTH: f32 = 280.0;

#[derive(Debug, Clone)]
pub struct Work {
    pub pane: WorkPane,
    pub sidebar: SideWant,
    pub side: SideWant,
    pub last_opened: Side,
    pub columns: ColumnDrag,
    // Why: Clear on the subject chip unbinds the conversation while the
    // subject stays shown; moving the pane binds again.
    pub cleared: bool,
    pub drive: DrivePage,
    pub drive_search: TextEdit,
    pub preview: Option<DrivePreview>,
    pub proposals: BTreeMap<String, Vec<ProposalCard>>,
    pub artifacts: Vec<ArtifactView>,
    pub draft: FormDraft,
    pub submitted: Option<FormSubmission>,
}

impl Default for Work {
    fn default() -> Self {
        Self {
            pane: WorkPane::new(),
            sidebar: SideWant {
                open: true,
                width: SIDEBAR_WIDTH,
            },
            side: SideWant {
                open: false,
                width: PANE_DEFAULT,
            },
            last_opened: Side::Sidebar,
            columns: ColumnDrag::default(),
            cleared: false,
            drive: DrivePage::default(),
            drive_search: TextEdit::default(),
            preview: None,
            proposals: BTreeMap::new(),
            artifacts: Vec::new(),
            draft: FormDraft::default(),
            submitted: None,
        }
    }
}

impl Work {
    pub fn artifact(&self, id: &str) -> Option<&ArtifactView> {
        self.artifacts.iter().find(|a| a.id == id)
    }

    pub fn cards(&self, document: &str) -> &[ProposalCard] {
        self.proposals.get(document).map_or(&[][..], Vec::as_slice)
    }

    const fn show(&mut self) {
        if !self.side.open {
            self.side.open = true;
            self.last_opened = Side::Pane;
        }
    }

    fn drop_card(&mut self, id: &str) {
        for cards in self.proposals.values_mut() {
            cards.retain(|c| c.id != id);
        }
    }
}

const fn clamped(width: f32, min: f32, max: f32) -> f32 {
    if width.is_finite() {
        width.round().clamp(min, max)
    } else {
        min
    }
}

// Why: a destination's id in the sidebar names the list the pane shows for
// it. The fixture holds the Drive's; Approvals, the Inbox and Settings are
// other groups' screens.
#[must_use]
pub fn destination_view(id: &str) -> Option<DestinationView> {
    (id == "drive").then_some(DestinationView::Drive)
}

pub fn apply_w(app: &mut FrameApp, intent: WorkIntent) {
    let work = &mut app.work;
    match intent {
        WorkIntent::ToggleSidebar => {
            let open = !app.sidebar_shown();
            app.set_open(open);
        },
        WorkIntent::TogglePane => {
            if work.side.open {
                work.side.open = false;
            } else {
                work.show();
            }
        },
        WorkIntent::ResizeSidebar(width) => {
            work.sidebar.width = clamped(width, SIDEBAR_MIN, SIDEBAR_MAX);
        },
        WorkIntent::ResizePane(width) => work.side.width = clamped(width, PANE_MIN, PANE_MAX),
        WorkIntent::Open(subject) => {
            work.pane.open(subject);
            work.cleared = false;
            work.show();
        },
        WorkIntent::Back => {
            work.pane.back();
            work.cleared = false;
        },
        WorkIntent::Forward => {
            work.pane.forward();
            work.cleared = false;
        },
        WorkIntent::Close => {
            work.pane.close();
            work.side.open = false;
        },
        WorkIntent::ClearBinding => work.cleared = true,
        WorkIntent::AskAbout => work.cleared = false,
        // Why: the fixture's instance takes every answer at once, so an
        // answered proposal leaves the review.
        WorkIntent::AcceptProposal(id) | WorkIntent::RejectProposal(id) => work.drop_card(&id),
        WorkIntent::AcceptAllProposals { document } => {
            work.proposals.remove(&document);
        },
        WorkIntent::ReloadProposals { document } => {
            if let Some(cards) = work.proposals.get_mut(&document) {
                for card in cards.iter_mut() {
                    if matches!(card.state, ProposalState::Conflict { .. }) {
                        card.state = ProposalState::Open;
                    }
                }
            }
        },
    }
}

// Why: a document row opens the document in the pane, a folder row opens
// or shuts; the rest of the Drive's presses are the live host's.
pub fn apply_drive(app: &mut FrameApp, intent: DriveIntent) {
    match intent {
        DriveIntent::Open(row) | DriveIntent::ToggleFolder(row) => {
            let Some(entry) = app.work.drive.entries.iter_mut().find(|e| e.id == row) else {
                return;
            };
            if entry.kind.is_folder() {
                entry.expanded = !entry.expanded;
                return;
            }
            let subject = WorkSubject::Document {
                id: entry.id.0.clone(),
                title: entry.name.clone(),
            };
            apply_w(app, WorkIntent::Open(subject));
        },
        DriveIntent::ClosePreview => apply_w(app, WorkIntent::Back),
        _ => {},
    }
}

// Why: the form writes each field into the draft it borrows; a submit is
// kept as sent and marks the form sending, as the live host does until the
// engine answers.
pub fn apply_a(app: &mut FrameApp, intent: ArtifactIntent) {
    if let ArtifactIntent::Submit(submission) = intent {
        app.work.submitted = Some(submission);
        app.work.draft.set_submitting(true);
    }
}
