//! The open workbook and deck carried live like a text document: opening
//! one for someone who may edit joins and fills the view from the snapshot,
//! a cell edit leaves as a push another window shows, a remote cell
//! arrives, a moved shape moves in the other window, a revoked session
//! turns the grid read only, viewer access never joins for writing, and
//! edits made offline go again, in order, after the rejoin.

use systemprompt_drive::client::{CollabApplied, CollabJoinMode, CollabJoined, CollabLiveEvent};
use systemprompt_drive::collab::LiveReplica;
use systemprompt_drive::collab::rich::LiveBlockKind;
use systemprompt_drive::collab::sheet::LiveCellWrite;
use systemprompt_identifiers::{DocumentEditSessionId, DocumentId, UserId};
use systemprompt_models::documents::AccessLevel;
use systemprompt_ui_views::drive::workspace::WorkspaceIntent;
use systemprompt_ui_views::frame::FrameIntent;
use systemprompt_ui_views::sheet::SheetAccess;
use systemprompt_ui_views::slides::{DeckFrame, SlideOp};

use super::super::destinations::drive::ID;
use super::super::drive::actions::DriveAnswer;
use super::super::drive::edit::{EditEffect, EditEvent, PushFailure, flush, on_event};
use super::super::drive::sheet::pasted;
use super::super::drive::slides::slides_apply;
use super::super::drive::ui::{follow_desks, workspace_intent};
use super::super::{Effect, Event, LiveApp, intents};
use super::drive_join::{DOC, listing, open_document};
use super::signed_in;

pub(super) const SHEET_MIME: &str =
    "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet";
pub(super) const DECK_MIME: &str =
    "application/vnd.openxmlformats-officedocument.presentationml.presentation";
const SESSION: &str = "5c6d7e8f-9a0b-4c1d-8e2f-3a4b5c6d7e8f";

/// The instance's side of one live workbook or deck, in process.
pub(super) struct Server {
    pub(super) doc: LiveReplica,
    seq: i64,
    peers: u64,
    session: DocumentEditSessionId,
}

impl Server {
    pub(super) fn sheet() -> Self {
        let mut doc = LiveReplica::open(&[], 99).unwrap_or_else(|e| panic!("open: {e}"));
        doc.add_sheet("Budget")
            .unwrap_or_else(|e| panic!("sheet: {e}"));
        Self::over(doc)
    }

    pub(super) fn text() -> Self {
        let mut doc = LiveReplica::open(&[], 99).unwrap_or_else(|e| panic!("open: {e}"));
        let id = doc
            .insert_block(None, &LiveBlockKind::Paragraph)
            .unwrap_or_else(|e| panic!("block: {e}"));
        doc.insert_text(&id, 0, "hello")
            .unwrap_or_else(|e| panic!("text: {e}"));
        Self::over(doc)
    }

    pub(super) fn deck() -> Self {
        let mut doc = LiveReplica::open(&[], 99).unwrap_or_else(|e| panic!("open: {e}"));
        doc.insert_slide(0, "Plan", "Points")
            .unwrap_or_else(|e| panic!("slide: {e}"));
        Self::over(doc)
    }

    fn over(mut doc: LiveReplica) -> Self {
        let _sent = doc.take_update();
        Self {
            doc,
            seq: 0,
            peers: 10,
            session: DocumentEditSessionId::new(SESSION),
        }
    }

    fn join(&mut self) -> Box<CollabJoined> {
        self.peers += 1;
        Box::new(CollabJoined {
            protocol: 1,
            session_id: self.session.clone(),
            snapshot: self.doc.snapshot().unwrap_or_else(|e| panic!("{e}")),
            version: self.doc.version(),
            seq: self.seq,
            head_revision: None,
            engine: "loro".to_owned(),
            wire_version: "1".to_owned(),
            model: "sheet".to_owned(),
            model_version: 1,
            level: AccessLevel::Edit,
            peer_id: self.peers,
        })
    }

    fn push(&mut self, update: &[u8]) -> CollabApplied {
        self.doc
            .apply_update(update)
            .unwrap_or_else(|e| panic!("server apply: {e}"));
        self.seq += 1;
        CollabApplied {
            seq: self.seq,
            version: self.doc.version(),
            missing: None,
        }
    }

    fn relay(&self, seq: i64, update: Vec<u8>) -> EditEvent {
        EditEvent::Live {
            id: doc_id(),
            event: Some(CollabLiveEvent::Update {
                session: self.session.clone(),
                seq,
                update,
                author: UserId::new("peer"),
            }),
        }
    }
}

pub(super) fn doc_id() -> DocumentId {
    DocumentId::new(DOC)
}

// Why: what `runner::settle` runs after every handler, without the runner.
pub(super) fn settle(app: &mut LiveApp) {
    flush(app);
    follow_desks(app);
}

pub(super) fn edits(app: &mut LiveApp) -> Vec<EditEffect> {
    app.take_effects()
        .into_iter()
        .filter_map(|e| match e {
            Effect::DriveEdit(effect) => Some(effect),
            _ => None,
        })
        .collect()
}

fn hear(app: &mut LiveApp, event: EditEvent) {
    on_event(app, event);
    settle(app);
}

// Why: answers what the window asked until it asks nothing more; each push
// is relayed to the other windows.
pub(super) fn pump(app: &mut LiveApp, server: &mut Server, others: &mut [&mut LiveApp]) -> usize {
    let mut pushed = 0;
    for _ in 0..64 {
        let asked = edits(app);
        if asked.is_empty() {
            break;
        }
        for effect in asked {
            match effect {
                EditEffect::Join { generation, .. } => {
                    let joined = server.join();
                    hear(
                        app,
                        EditEvent::Joined {
                            id: doc_id(),
                            generation,
                            result: Ok(joined),
                        },
                    );
                },
                EditEffect::Push {
                    update, generation, ..
                } => {
                    let applied = server.push(&update);
                    for other in others.iter_mut() {
                        hear(other, server.relay(applied.seq, update.clone()));
                    }
                    pushed += 1;
                    hear(
                        app,
                        EditEvent::Pushed {
                            id: doc_id(),
                            generation,
                            result: Ok(applied),
                        },
                    );
                },
                EditEffect::Wake {
                    at,
                    probe,
                    generation,
                    ..
                } => {
                    hear(
                        app,
                        EditEvent::Due {
                            id: doc_id(),
                            at,
                            probe,
                            generation,
                        },
                    );
                },
                _ => {},
            }
        }
    }
    pushed
}

pub(super) fn browsing_as(format: &str, mime: &str, access: &str) -> LiveApp {
    let mut app = signed_in();
    app.on(Event::Enabled(Some(vec![ID.to_owned()])));
    intents::frame(&mut app, FrameIntent::OpenDestination(ID.to_owned()));
    let mut listed = listing(format, mime);
    listed.documents[0].my_access = Some(access.to_owned());
    let generation = app.drive.actions.generation;
    app.on(Event::DriveAction(DriveAnswer::Listed {
        generation,
        result: Ok(listed),
    }));
    app.take_effects();
    app
}

pub(super) fn opened(format: &str, mime: &str, server: &mut Server) -> LiveApp {
    let mut app = browsing_as(format, mime, "owner");
    open_document(&mut app, DOC);
    settle(&mut app);
    pump(&mut app, server, &mut []);
    app
}

fn cell(app: &LiveApp, row: usize, col: usize) -> String {
    let desk = app.drive.ui.desks.sheet.as_ref();
    desk.map_or_else(String::new, |d| {
        d.state().pages()[0].input(row, col).to_owned()
    })
}

fn paste(app: &mut LiveApp, text: &str) {
    pasted(app, text);
    settle(app);
}

#[test]
fn a_cell_edit_leaves_as_a_push_and_a_second_window_shows_it() {
    let mut server = Server::sheet();
    let mut a = opened("xlsx", SHEET_MIME, &mut server);
    let mut b = opened("xlsx", SHEET_MIME, &mut server);
    let access = a.drive.ui.desks.sheet.as_ref().map(|d| d.state().access());
    assert_eq!(
        access,
        Some(SheetAccess::Edit),
        "the joined workbook takes edits"
    );
    paste(&mut a, "42");
    assert_eq!(pump(&mut a, &mut server, &mut [&mut b]), 1);
    assert_eq!(server.doc.read_sheets()[0].cells[&(0, 0)].input, "42");
    assert_eq!(cell(&b, 0, 0), "42", "the other window shows the cell");
}

#[test]
fn a_remote_cell_arrives_in_the_grid() {
    let mut server = Server::sheet();
    let mut app = opened("xlsx", SHEET_MIME, &mut server);
    let snapshot = server.doc.snapshot().unwrap_or_else(|e| panic!("{e}"));
    let mut other = LiveReplica::open(&snapshot, 50).unwrap_or_else(|e| panic!("{e}"));
    let sheet = other.read_sheets()[0].id.clone();
    let write = LiveCellWrite {
        row: 1,
        col: 2,
        value: "7".to_owned(),
    };
    other
        .write_cells(&sheet, &[write])
        .unwrap_or_else(|e| panic!("{e}"));
    let update = other
        .take_update()
        .unwrap_or_else(|e| panic!("{e}"))
        .unwrap_or_else(|| panic!("an update"));
    hear(&mut app, server.relay(1, update));
    assert_eq!(cell(&app, 1, 2), "7");
}

#[test]
fn a_shape_moved_in_one_window_moves_in_the_other() {
    let mut server = Server::deck();
    let mut a = opened("pptx", DECK_MIME, &mut server);
    let mut b = opened("pptx", DECK_MIME, &mut server);
    let first = |app: &LiveApp| {
        app.drive
            .ui
            .desks
            .deck
            .as_ref()
            .map(|d| d.deck().slides[0].shapes[0].clone())
    };
    let shape = first(&a).unwrap_or_else(|| panic!("the deck read from the snapshot"));
    let frame = DeckFrame {
        x: shape.frame.x + 40,
        ..shape.frame
    };
    slides_apply(
        &mut a,
        &SlideOp::SetFrame {
            shape: shape.id,
            frame,
        },
    );
    settle(&mut a);
    assert_eq!(pump(&mut a, &mut server, &mut [&mut b]), 1);
    assert_eq!(first(&b).map(|s| s.frame), Some(frame));
}

#[test]
fn a_revoked_session_turns_the_workbook_read_only() {
    let mut server = Server::sheet();
    let mut app = opened("xlsx", SHEET_MIME, &mut server);
    hear(
        &mut app,
        EditEvent::Live {
            id: doc_id(),
            event: Some(CollabLiveEvent::Revoked),
        },
    );
    let access = app
        .drive
        .ui
        .desks
        .sheet
        .as_ref()
        .map(|d| d.state().access());
    assert_eq!(access, Some(SheetAccess::View));
    assert!(
        edits(&mut app)
            .iter()
            .any(|e| matches!(e, EditEffect::CloseLive(_)))
    );
    paste(&mut app, "9");
    assert!(
        edits(&mut app)
            .iter()
            .all(|e| !matches!(e, EditEffect::Push { .. }))
    );
}

#[test]
fn viewer_access_never_joins_for_writing() {
    let mut app = browsing_as("xlsx", SHEET_MIME, "viewer");
    open_document(&mut app, DOC);
    settle(&mut app);
    let asked = edits(&mut app);
    assert!(
        asked.iter().any(|e| matches!(
            e,
            EditEffect::Join {
                mode: CollabJoinMode::View,
                ..
            }
        )),
        "{asked:?}"
    );
    assert!(asked.iter().all(|e| !matches!(
        e,
        EditEffect::Join {
            mode: CollabJoinMode::Edit,
            ..
        }
    )));
}

fn probe_of(asked: Vec<EditEffect>) -> u64 {
    asked
        .into_iter()
        .find_map(|e| match e {
            EditEffect::Wake {
                at, probe: true, ..
            } => Some(at),
            _ => None,
        })
        .unwrap_or_else(|| panic!("a probe"))
}

// Why: the first edit's push finds the instance gone; a second is made
// offline; once the probe answers, the rejoin sends both, in order.
fn offline_then_back(app: &mut LiveApp, server: &mut Server, edit: &dyn Fn(&mut LiveApp, usize)) {
    edit(app, 0);
    for effect in edits(app) {
        if let EditEffect::Wake {
            at,
            probe: false,
            generation,
            ..
        } = effect
        {
            hear(
                app,
                EditEvent::Due {
                    id: doc_id(),
                    at,
                    probe: false,
                    generation,
                },
            );
        }
    }
    assert!(
        edits(app)
            .iter()
            .any(|e| matches!(e, EditEffect::Push { .. }))
    );
    let generation = app.drive.ui.desks.generation;
    hear(
        app,
        EditEvent::Pushed {
            id: doc_id(),
            generation,
            result: Err(PushFailure::Unreachable),
        },
    );
    let probe = probe_of(edits(app));
    edit(app, 1);
    let _held = edits(app);
    hear(
        app,
        EditEvent::Due {
            id: doc_id(),
            at: probe,
            probe: true,
            generation,
        },
    );
    assert_eq!(pump(app, server, &mut []), 2, "each held edit goes again");
}

#[test]
fn workbook_edits_made_offline_go_again_after_the_rejoin() {
    let mut server = Server::sheet();
    let mut app = opened("xlsx", SHEET_MIME, &mut server);
    offline_then_back(&mut app, &mut server, &|app, n| {
        paste(app, if n == 0 { "1" } else { "x\ty" });
    });
    let cells = &server.doc.read_sheets()[0].cells;
    assert_eq!(cells[&(0, 0)].input, "x");
    assert_eq!(cells[&(0, 1)].input, "y");
}

#[test]
fn deck_edits_made_offline_go_again_after_the_rejoin() {
    let mut server = Server::deck();
    let mut app = opened("pptx", DECK_MIME, &mut server);
    let slide = app
        .drive
        .ui
        .desks
        .deck
        .as_ref()
        .map(|d| d.deck().slides[0].clone());
    let slide = slide.unwrap_or_else(|| panic!("the deck read from the snapshot"));
    let shape = slide.shapes[0].clone();
    let frame = DeckFrame {
        y: shape.frame.y + 24,
        ..shape.frame
    };
    offline_then_back(&mut app, &mut server, &|app, n| {
        let op = if n == 0 {
            SlideOp::SetFrame {
                shape: shape.id.clone(),
                frame,
            }
        } else {
            SlideOp::InsertTextBox {
                slide: slide.id.clone(),
                words: "Later".to_owned(),
            }
        };
        slides_apply(app, &op);
        settle(app);
    });
    let held = &server.doc.read_deck()[0];
    assert_eq!(held.shapes.len(), slide.shapes.len() + 1);
    assert!(
        held.shapes
            .iter()
            .any(|s| s.id == shape.id && s.frame.y == frame.y)
    );
}

#[test]
fn present_on_a_deck_presents_its_slides() {
    let mut server = Server::deck();
    let mut app = opened("pptx", DECK_MIME, &mut server);
    workspace_intent(&mut app, WorkspaceIntent::Present);
    let presenting = |app: &LiveApp| {
        app.drive
            .ui
            .desks
            .deck
            .as_ref()
            .is_some_and(|d| d.state().presenting().is_some())
    };
    assert!(presenting(&app), "the deck presents its own slides");
    assert!(
        !app.drive.ui.workspace.presenting,
        "the workspace's own presenting view stays away"
    );
    workspace_intent(&mut app, WorkspaceIntent::ExitPresent);
    assert!(!presenting(&app), "and Exit puts the editor back");
}
