//! The live tour's section states (F-D32): each section flipped by the switch
//! so the conversation holds the centre with the section in the pane beside
//! it, the Brain as its graph, the Drive's document in the centre with its
//! drawer in the pane, and Governance's table narrowed to what was denied.

use systemprompt_ui_desktop::live::destinations::{brain, governance};
use systemprompt_ui_desktop::live::{LiveApp, Page, work};
use systemprompt_ui_views::brain::{BrainIntent, BrainLayout};
use systemprompt_ui_views::frame::work::{DestinationView, SectionMode};
use systemprompt_ui_views::governance::GovernanceIntent;

use super::states::{brain_proposals, drive_document, drive_tree};
use super::states_inbox::inbox_unread;
use super::states_session::governance_denial;
use super::{Observed, SceneError, settled};

fn chat(mut app: LiveApp, view: DestinationView) -> Result<LiveApp, SceneError> {
    work::show_section(&mut app, view, SectionMode::Chat);
    if app.page != Page::Session || !work::shows(&app, view) {
        return Err(SceneError::Unmet(
            "the switch did not put the conversation in the centre",
        ));
    }
    Ok(settled(app))
}

pub(super) fn drive_chat(o: &Observed) -> Result<LiveApp, SceneError> {
    chat(drive_tree(o)?, DestinationView::Drive)
}

pub(super) fn brain_chat(o: &Observed) -> Result<LiveApp, SceneError> {
    chat(brain_proposals(o)?, DestinationView::Brain)
}

pub(super) fn governance_chat(o: &Observed) -> Result<LiveApp, SceneError> {
    chat(governance_denial(o)?, DestinationView::Governance)
}

pub(super) fn inbox_chat(o: &Observed) -> Result<LiveApp, SceneError> {
    chat(inbox_unread(o)?, DestinationView::Inbox)
}

pub(super) fn brain_graph(o: &Observed) -> Result<LiveApp, SceneError> {
    let mut app = brain_proposals(o)?;
    brain::intent(&mut app, BrainIntent::Show(BrainLayout::Graph));
    Ok(settled(app))
}

pub(super) fn drive_document_side(o: &Observed) -> Result<LiveApp, SceneError> {
    let mut app = drive_document(o)?;
    work::centre::toggle_side(&mut app);
    if !work::centre::side_shown(&app) {
        return Err(SceneError::Unmet("the document's drawer did not open"));
    }
    Ok(settled(app))
}

pub(super) fn drive_document_chat(o: &Observed) -> Result<LiveApp, SceneError> {
    chat(drive_document(o)?, DestinationView::Drive)
}

pub(super) fn governance_denied(o: &Observed) -> Result<LiveApp, SceneError> {
    let mut app = governance_denial(o)?;
    governance::intent(&mut app, GovernanceIntent::ShowDenied);
    Ok(settled(app))
}
