//! The live tour's destination states: the Drive empty, as a folder tree
//! and with a document open; the Brain with a proposal waiting and with it
//! accepted; the working pane opened with nothing in it; and, from
//! `states_session`, Governance and a replayed tool part;
//! and, from `states_inbox`, the inbox unread, read and empty.
//! Each is the live reading with the part the services cannot produce on
//! demand fed through the live reducer.

use serde_json::{Value, json};
use systemprompt_harness::client::screen::drive::PreviewText;
use systemprompt_harness::members::brain::{BrainFeed, BrainStatus};
use systemprompt_models::brain::BrainProposal;
use systemprompt_models::documents::client::{DriveFolder, DriveListing};
use systemprompt_ui_desktop::live::destinations::brain::BrainEvent;
use systemprompt_ui_desktop::live::destinations::drive::{DriveEvent, DriveProblem, PreviewRead};
use systemprompt_ui_desktop::live::destinations::{brain, drive};
use systemprompt_ui_desktop::live::{Event, LiveApp, work};
use systemprompt_ui_views::brain::BrainIntent;
use systemprompt_ui_views::drive::DriveIntent;
use systemprompt_ui_views::frame::work::{DestinationView, WorkIntent};
use systemprompt_ui_views::transcript::RowRef;

use super::states_inbox::{inbox_empty, inbox_read, inbox_unread};
use super::states_section::{
    brain_chat, brain_graph, drive_chat, drive_document_chat, drive_document_side, governance_chat,
    governance_denied, inbox_chat,
};
use super::states_session::{create_replayed, governance_decision, governance_denial};
use super::{Observed, Scene, SceneError, settled, signed_in};

pub(super) const FOLDER: &str = "5a6b7c8d-9e0f-4a1b-8c2d-3e4f5a6b7c8d";
pub(super) const NESTED: &str = "6b7c8d9e-0f1a-4b2c-8d3e-4f5a6b7c8d9e";
pub(super) const DOCUMENT: &str = "7d1c2b3a-4e5f-4a6b-8c7d-9e0f1a2b3c4d";
pub(super) const PROPOSAL: &str = "0b6f2d4e-1a3c-4e5f-8a7b-9c0d1e2f3a4b";
pub(super) const REVISION: &str = "1c2d3e4f-5a6b-4c7d-8e9f-0a1b2c3d4e5f";
const OWNER: &str = "2d3e4f5a-6b7c-4d8e-9f0a-1b2c3d4e5f6a";
const WHEN: &str = "2026-01-01T00:00:00Z";
const PLAN: &str = "# Launch plan\n\nThe launch moved to Thursday.\n";

pub(super) const SCENES: &[Scene] = &[
    Scene {
        name: "drive empty",
        build: drive_empty,
    },
    Scene {
        name: "drive tree",
        build: drive_tree,
    },
    Scene {
        name: "drive document",
        build: drive_document,
    },
    Scene {
        name: "brain proposals",
        build: brain_proposals,
    },
    Scene {
        name: "brain accepted",
        build: brain_accepted,
    },
    Scene {
        name: "governance denial",
        build: governance_denial,
    },
    Scene {
        name: "governance decision",
        build: governance_decision,
    },
    Scene {
        name: "pane empty",
        build: pane_empty,
    },
    Scene {
        name: "drive_create replayed",
        build: create_replayed,
    },
    Scene {
        name: "inbox unread",
        build: inbox_unread,
    },
    Scene {
        name: "inbox read",
        build: inbox_read,
    },
    Scene {
        name: "inbox empty",
        build: inbox_empty,
    },
    Scene {
        name: "drive chat",
        build: drive_chat,
    },
    Scene {
        name: "brain chat",
        build: brain_chat,
    },
    Scene {
        name: "governance chat",
        build: governance_chat,
    },
    Scene {
        name: "inbox chat",
        build: inbox_chat,
    },
    Scene {
        name: "brain graph",
        build: brain_graph,
    },
    Scene {
        name: "drive document drawer",
        build: drive_document_side,
    },
    Scene {
        name: "drive document chat",
        build: drive_document_chat,
    },
    Scene {
        name: "governance denied only",
        build: governance_denied,
    },
];

pub(super) fn decode<T: serde::de::DeserializeOwned>(value: Value) -> Result<T, SceneError> {
    serde_json::from_value(value).map_err(SceneError::from)
}

fn folder(id: &str, parent: Option<&str>, name: &str) -> Value {
    json!({
        "id": id,
        "parent_id": parent,
        "name": name,
        "owner_user_id": OWNER,
        "created_at": WHEN,
        "updated_at": WHEN
    })
}

fn document(id: &str, name: &str) -> Value {
    json!({
        "id": id,
        "name": name,
        "format": "markdown",
        "mime_type": "text/markdown",
        "head_revision_id": REVISION,
        "owner_user_id": OWNER,
        "created_at": WHEN,
        "updated_at": WHEN,
        "size_bytes": PLAN.len(),
        "my_access": "owner"
    })
}

// Why: the Drive opened as the header's tab opens it, then answered with
// the folders and the page given, as the instance answers its reads.
fn drive_with(
    o: &Observed,
    listed: DriveListing,
    folders: Vec<DriveFolder>,
) -> Result<LiveApp, SceneError> {
    let mut app = signed_in(o)?;
    work::open_destination(&mut app, DestinationView::Drive);
    if !drive::is_open(&app) {
        return Err(SceneError::NotAdmitted(drive::ID));
    }
    let generation = app.drive.browse.generation;
    app.on(Event::Drive(DriveEvent::Folders(Ok(folders))));
    app.on(Event::Drive(DriveEvent::Documents {
        generation,
        result: Ok(listed),
    }));
    Ok(app)
}

fn tree(o: &Observed) -> Result<LiveApp, SceneError> {
    let folders = vec![
        folder(FOLDER, None, "Harness walk"),
        folder(NESTED, Some(FOLDER), "Plans"),
    ];
    let held: Vec<DriveFolder> = decode(Value::Array(folders.clone()))?;
    let listed = decode(json!({
        "folders": folders,
        "documents": [document(DOCUMENT, "Launch plan.md")],
        "next_cursor": null
    }))?;
    drive_with(o, listed, held)
}

fn drive_empty(o: &Observed) -> Result<LiveApp, SceneError> {
    drive_with(o, DriveListing::default(), Vec::new()).map(settled)
}

pub(super) fn drive_tree(o: &Observed) -> Result<LiveApp, SceneError> {
    tree(o).map(settled)
}

pub(super) fn drive_document(o: &Observed) -> Result<LiveApp, SceneError> {
    let mut app = tree(o)?;
    drive::intent(
        &mut app,
        DriveIntent::Open(RowRef(format!("doc:{DOCUMENT}"))),
    );
    let id = app
        .drive
        .open
        .as_ref()
        .map(|open| open.id.clone())
        .ok_or(SceneError::Unmet("the document did not open"))?;
    let text = PreviewText {
        markdown: PLAN.to_owned(),
        ..PreviewText::default()
    };
    let read = PreviewRead {
        detail: Err(DriveProblem::Withheld),
        text: Ok(text),
        revisions: Ok(Vec::new()),
        threads: Ok(Vec::new()),
    };
    app.on(Event::Drive(DriveEvent::Preview {
        id,
        read: Box::new(read),
    }));
    Ok(settled(app))
}

fn proposal() -> Result<BrainProposal, SceneError> {
    decode(json!({
        "id": PROPOSAL,
        "analysis": "coverage",
        "kind": "fact_actions",
        "status": "open",
        "summary": "Record that the launch moved to Thursday",
        "body": {
            "project": null,
            "recalls": 12,
            "empty": 3,
            "action": "add_kind_or_pathway"
        },
        "created_at": WHEN,
        "decided_by": null,
        "decided_at": null
    }))
}

fn queued(o: &Observed) -> Result<LiveApp, SceneError> {
    let mut app = signed_in(o)?;
    if !brain::admitted(&app) {
        return Err(SceneError::NotAdmitted(brain::ID));
    }
    let feed = BrainFeed {
        status: BrainStatus::Enabled,
        ..BrainFeed::default()
    };
    app.on(Event::Brain(BrainEvent::Feed(feed)));
    work::open_destination(&mut app, DestinationView::Brain);
    app.on(Event::Brain(BrainEvent::Proposals(Ok(vec![proposal()?]))));
    Ok(app)
}

pub(super) fn brain_proposals(o: &Observed) -> Result<LiveApp, SceneError> {
    queued(o).map(settled)
}

// Why: Accept pressed on the card and the instance's yes, so the card
// draws its outcome.
fn brain_accepted(o: &Observed) -> Result<LiveApp, SceneError> {
    let mut app = queued(o)?;
    let card = RowRef(PROPOSAL.to_owned());
    brain::intent(&mut app, BrainIntent::Accept(card.clone()));
    let id = app
        .brain
        .proposal_id(&card)
        .ok_or(SceneError::Unmet("the proposal is not in the queue"))?;
    app.on(Event::Brain(BrainEvent::Decided { id, result: Ok(()) }));
    Ok(settled(app))
}

// Why: the pane toggled open with nothing chosen: the empty state and its
// destination actions.
fn pane_empty(o: &Observed) -> Result<LiveApp, SceneError> {
    let mut app = signed_in(o)?;
    work::work(&mut app, WorkIntent::TogglePane);
    if !app.work.side.open || app.work.pane.current().is_some() {
        return Err(SceneError::Unmet("the pane did not open empty"));
    }
    Ok(settled(app))
}
