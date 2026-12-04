//! The open text document edited in place: opening it for someone who may
//! edit joins the session and a typed edit leaves as a push, a remote
//! update reaches the editor, a contended push waits and goes again, a
//! revoked session turns read only with its notice, edits made offline
//! flush in order once the instance answers, read-only access never joins
//! for writing, Read rejoins in view mode, two windows sharing one session
//! through their effects converge, and Download while editing saves what the
//! session holds.

use systemprompt_drive::client::{CollabApplied, CollabJoinMode, CollabJoined, CollabLiveEvent};
use systemprompt_drive::collab::LiveReplica;
use systemprompt_drive::collab::rich::LiveBlockKind;
use systemprompt_identifiers::{DocumentEditSessionId, DocumentId, DocumentNodeId, UserId};
use systemprompt_models::documents::AccessLevel;
use systemprompt_ui_tour::capture;
use systemprompt_ui_tour::cell::BRAND_SCHEME;
use systemprompt_ui_views::components::editor::{
    BlockEditor, BlockKind, EditBlock, EditCommand, EditMark, EditorLens, MarkSpan,
    editor_view_with,
};
use systemprompt_ui_views::components::theme::current;
use systemprompt_ui_views::components::theme::rune::{Cx, El, Env, Key, KeyEvent, Mods, Runtime};
use systemprompt_ui_views::drive::workspace::{DocModeIntent, WorkspaceIntent};
use systemprompt_ui_views::editor::collab::{
    CollabLink, CollabNotice, CollabPushRefusal, CollabSession,
};
use systemprompt_ui_views::editor::{EditAccess, ReadReason};
use systemprompt_ui_views::frame::FrameIntent;

use super::super::destinations::drive::ID;
use super::super::drive::actions::DriveAnswer;
use super::super::drive::edit::{
    EditEffect, EditEvent, JoinRefusal, PushFailure, flush, mode_intent, on_event,
};
use super::super::drive::ui::workspace_intent;
use super::super::platform_requests::PlatformEffect;
use super::super::{Effect, Event, LiveApp, intents, view};
use super::drive_join::{DOC, browsing, listing, open_document};
use super::signed_in;

const SESSION: &str = "4b5c6d7e-8f90-4a1b-9c2d-3e4f5a6b7c8d";

/// The instance's side of one edit session, in process.
pub(super) struct Server {
    pub(super) doc: LiveReplica,
    seq: i64,
    peers: u64,
    pub(super) session: DocumentEditSessionId,
}

impl Server {
    fn new() -> Self {
        Self::holding(&[(LiveBlockKind::Paragraph, "hello")])
    }

    // Why: a session whose document already holds these blocks, in order.
    pub(super) fn holding(blocks: &[(LiveBlockKind, &str)]) -> Self {
        let mut doc = LiveReplica::open(&[], 99).unwrap_or_else(|e| panic!("open: {e}"));
        let mut last: Option<DocumentNodeId> = None;
        for (kind, words) in blocks {
            let id = doc
                .insert_block(last.as_ref(), kind)
                .unwrap_or_else(|e| panic!("block: {e}"));
            doc.insert_text(&id, 0, words)
                .unwrap_or_else(|e| panic!("text: {e}"));
            last = Some(id);
        }
        let _sent = doc.take_update();
        Self {
            doc,
            seq: 0,
            peers: 10,
            session: DocumentEditSessionId::new(SESSION),
        }
    }

    pub(super) fn join(&mut self, level: AccessLevel) -> Box<CollabJoined> {
        self.peers += 1;
        Box::new(CollabJoined {
            protocol: 1,
            session_id: self.session.clone(),
            snapshot: self
                .doc
                .snapshot()
                .unwrap_or_else(|e| panic!("snapshot: {e}")),
            version: self.doc.version(),
            seq: self.seq,
            head_revision: None,
            engine: "loro".to_owned(),
            wire_version: "1".to_owned(),
            model: "rich".to_owned(),
            model_version: 1,
            level,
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

    fn texts(&self) -> Vec<String> {
        self.doc
            .read_document()
            .blocks
            .iter()
            .map(systemprompt_drive::collab::rich::LiveBlock::text)
            .collect()
    }
}

pub(super) fn doc_id() -> DocumentId {
    DocumentId::new(DOC)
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

// Why: the open session's generation, which every answer to it echoes.
pub(super) fn generation_of(app: &LiveApp) -> u64 {
    app.drive.ui.edit.live.as_ref().map_or(0, |l| l.generation)
}

pub(super) fn hear(app: &mut LiveApp, event: EditEvent) {
    on_event(app, event);
    flush(app);
}

fn update_of(effect: &EditEffect) -> Option<Vec<u8>> {
    match effect {
        EditEffect::Push { update, .. } => Some(update.clone()),
        _ => None,
    }
}

// Why: answers what the window asked until it asks nothing more: joins,
// pushes (each relayed to the other windows), and every timer at once.
pub(super) fn pump(
    app: &mut LiveApp,
    server: &mut Server,
    others: &mut [&mut LiveApp],
) -> Vec<Vec<u8>> {
    let mut pushed = Vec::new();
    for _ in 0..64 {
        let asked = edits(app);
        if asked.is_empty() {
            break;
        }
        for effect in asked {
            match effect {
                EditEffect::Join { generation, .. } => {
                    let joined = server.join(AccessLevel::Edit);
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
                        hear(
                            other,
                            EditEvent::Live {
                                id: doc_id(),
                                event: Some(CollabLiveEvent::Update {
                                    session: server.session.clone(),
                                    seq: applied.seq,
                                    update: update.clone(),
                                    author: UserId::new("peer"),
                                }),
                            },
                        );
                    }
                    pushed.push(update);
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

pub(super) fn opened(server: &mut Server) -> LiveApp {
    let mut app = browsing("markdown", "text/markdown");
    open_document(&mut app, DOC);
    flush(&mut app);
    pump(&mut app, server, &mut []);
    app
}

fn texts(editor: &BlockEditor) -> Vec<String> {
    editor.doc().blocks().iter().map(EditBlock::plain).collect()
}

pub(super) fn command(app: &mut LiveApp, run: &EditCommand) {
    app.drive.ui.edit.editor.command(run);
    flush(app);
}

fn notice(app: &LiveApp) -> CollabNotice {
    app.drive
        .ui
        .edit
        .session()
        .map_or_else(|| panic!("a session"), CollabSession::notice)
}

const fn me(app: &LiveApp) -> &BlockEditor {
    &app.drive.ui.edit.editor
}

const fn me_mut(app: &mut LiveApp) -> &mut BlockEditor {
    &mut app.drive.ui.edit.editor
}

const LENS: EditorLens<LiveApp> = EditorLens {
    read: me,
    write: me_mut,
};

fn draw(app: &LiveApp, cx: &mut Cx<LiveApp>) -> El {
    let t = current().tokens(app.dark(cx.system_dark()));
    editor_view_with(t, &app.drive.ui.edit.editor, LENS)
}

#[test]
fn opening_an_editable_text_document_joins_and_a_typed_edit_leaves_as_a_push() {
    let mut server = Server::new();
    let mut app = browsing("markdown", "text/markdown");
    open_document(&mut app, DOC);
    flush(&mut app);
    let asked = edits(&mut app);
    assert!(
        asked.iter().any(|e| matches!(
            e,
            EditEffect::Join {
                mode: CollabJoinMode::Edit,
                ..
            }
        )),
        "{asked:?}"
    );
    let joined = server.join(AccessLevel::Edit);
    let generation = generation_of(&app);
    hear(
        &mut app,
        EditEvent::Joined {
            id: doc_id(),
            generation,
            result: Ok(joined),
        },
    );
    let opened = edits(&mut app);
    assert!(
        opened.iter().any(|e| matches!(e, EditEffect::OpenLive(_))),
        "{opened:?}"
    );
    assert!(
        opened
            .iter()
            .any(|e| matches!(e, EditEffect::Awareness { .. }))
    );
    assert_eq!(texts(me(&app)), ["hello"]);
    assert!(!me(&app).is_read_only());
    let mut rt = Runtime::new(app, draw, (900.0, 700.0), Env::new(false, 2.0));
    rt.check_live_only(false);
    rt.frame(0.0);
    rt.update(|_, tx| tx.focus("drive-doc-field", false));
    for _ in 0..10 {
        rt.frame(1.0 / 60.0);
    }
    for c in ["O", "K", " "] {
        rt.key(KeyEvent {
            key: Key::Text(c.to_owned()),
            mods: Mods::default(),
        });
        rt.frame(1.0 / 60.0);
    }
    let mut pushed = Vec::new();
    rt.update(|app, _| {
        flush(app);
        pushed = pump(app, &mut server, &mut []);
    });
    assert_eq!(pushed.len(), 1, "one push carries the typed run");
    assert_eq!(server.texts(), ["OK hello"]);
}

#[test]
fn a_remote_update_arrives_and_the_editor_shows_it() {
    let mut server = Server::new();
    let mut app = opened(&mut server);
    let mut other = LiveReplica::open(&server.doc.snapshot().unwrap_or_else(|e| panic!("{e}")), 50)
        .unwrap_or_else(|e| panic!("open: {e}"));
    let block: DocumentNodeId = other.read_document().blocks[0].id.clone();
    other
        .insert_text(&block, 5, " world")
        .unwrap_or_else(|e| panic!("text: {e}"));
    let update = other
        .take_update()
        .unwrap_or_else(|e| panic!("take: {e}"))
        .unwrap_or_else(|| panic!("an update"));
    hear(
        &mut app,
        EditEvent::Live {
            id: doc_id(),
            event: Some(CollabLiveEvent::Update {
                session: server.session.clone(),
                seq: 1,
                update,
                author: UserId::new("ada"),
            }),
        },
    );
    assert_eq!(texts(me(&app)), ["hello world"]);
}

#[test]
fn a_contended_push_waits_its_turn_then_goes_again() {
    let mut server = Server::new();
    let mut app = opened(&mut server);
    command(&mut app, &EditCommand::SelectAll);
    command(&mut app, &EditCommand::ToggleMark(EditMark::Bold));
    let mut first = None;
    for effect in edits(&mut app) {
        if let EditEffect::Wake { at, generation, .. } = effect {
            hear(
                &mut app,
                EditEvent::Due {
                    id: doc_id(),
                    at,
                    probe: false,
                    generation,
                },
            );
        }
    }
    for effect in edits(&mut app) {
        first = first.or_else(|| update_of(&effect));
    }
    let first = first.unwrap_or_else(|| panic!("a push"));
    let generation = generation_of(&app);
    hear(
        &mut app,
        EditEvent::Pushed {
            id: doc_id(),
            generation,
            result: Err(PushFailure::Refused(CollabPushRefusal::Contended {
                retry_after_ms: Some(500),
            })),
        },
    );
    assert_eq!(notice(&app), CollabNotice::Contended);
    let waits = edits(&mut app);
    assert!(
        waits.iter().all(|e| update_of(e).is_none()),
        "nothing goes before the wait"
    );
    let pushed = {
        for effect in waits {
            if let EditEffect::Wake { at, generation, .. } = effect {
                hear(
                    &mut app,
                    EditEvent::Due {
                        id: doc_id(),
                        at,
                        probe: false,
                        generation,
                    },
                );
            }
        }
        edits(&mut app).iter().find_map(update_of)
    };
    assert_eq!(pushed, Some(first), "the same update goes again");
}

#[test]
fn a_session_revoked_mid_edit_turns_read_only_with_its_notice() {
    let mut server = Server::new();
    let mut app = opened(&mut server);
    hear(
        &mut app,
        EditEvent::Live {
            id: doc_id(),
            event: Some(CollabLiveEvent::Revoked),
        },
    );
    assert_eq!(notice(&app), CollabNotice::Revoked);
    assert!(me(&app).is_read_only());
    assert_eq!(
        app.drive.ui.edit.chrome.access,
        EditAccess::ReadOnly(ReadReason::Revoked)
    );
    assert!(
        edits(&mut app)
            .iter()
            .any(|e| matches!(e, EditEffect::CloseLive(_)))
    );
    command(&mut app, &EditCommand::SetKind(BlockKind::Quote));
    assert!(
        edits(&mut app).is_empty(),
        "a read-only editor sends nothing"
    );
}

#[test]
fn edits_made_offline_flush_in_order_once_the_instance_answers() {
    let mut server = Server::new();
    let mut app = opened(&mut server);
    command(&mut app, &EditCommand::SelectAll);
    command(&mut app, &EditCommand::ToggleMark(EditMark::Bold));
    for effect in edits(&mut app) {
        if let EditEffect::Wake { at, generation, .. } = effect {
            hear(
                &mut app,
                EditEvent::Due {
                    id: doc_id(),
                    at,
                    probe: false,
                    generation,
                },
            );
        }
    }
    assert!(edits(&mut app).iter().any(|e| update_of(e).is_some()));
    let generation = generation_of(&app);
    hear(
        &mut app,
        EditEvent::Pushed {
            id: doc_id(),
            generation,
            result: Err(PushFailure::Unreachable),
        },
    );
    assert_eq!(
        app.drive.ui.edit.session().map(CollabSession::link),
        Some(CollabLink::Offline)
    );
    let probe = edits(&mut app)
        .into_iter()
        .find_map(|e| match e {
            EditEffect::Wake {
                at, probe: true, ..
            } => Some(at),
            _ => None,
        })
        .unwrap_or_else(|| panic!("a probe"));
    command(
        &mut app,
        &EditCommand::SetKind(BlockKind::Heading { level: 2 }),
    );
    command(&mut app, &EditCommand::ToggleMark(EditMark::Italic));
    assert_eq!(notice(&app), CollabNotice::Offline { waiting: 3 });
    let _held = edits(&mut app);
    hear(
        &mut app,
        EditEvent::Due {
            id: doc_id(),
            at: probe,
            probe: true,
            generation,
        },
    );
    let pushed = pump(&mut app, &mut server, &mut []);
    assert_eq!(pushed.len(), 3, "each held edit goes, in the order made");
    let block = &server.doc.read_document().blocks[0];
    assert_eq!(block.kind, LiveBlockKind::Heading { level: 2 });
    assert!(block.runs.iter().all(|r| r.marks.bold && r.marks.italic));
    assert_eq!(notice(&app), CollabNotice::Saved);
}

#[test]
fn read_only_access_joins_but_never_for_writing() {
    let mut app = signed_in();
    app.on(Event::Enabled(Some(vec![ID.to_owned()])));
    intents::frame(&mut app, FrameIntent::OpenDestination(ID.to_owned()));
    let mut read_only = listing("markdown", "text/markdown");
    read_only.documents[0].my_access = Some("viewer".to_owned());
    let generation = app.drive.actions.generation;
    app.on(Event::DriveAction(DriveAnswer::Listed {
        generation,
        result: Ok(read_only),
    }));
    open_document(&mut app, DOC);
    flush(&mut app);
    let asked = edits(&mut app);
    assert!(
        asked.iter().all(|e| !matches!(
            e,
            EditEffect::Join {
                mode: CollabJoinMode::Edit,
                ..
            }
        )),
        "{asked:?}"
    );
    mode_intent(&mut app, DocModeIntent::Edit);
    flush(&mut app);
    assert!(edits(&mut app).is_empty(), "Edit asks for no other join");
    assert!(app.drive.ui.edit.live.is_some());
}

#[test]
fn read_rejoins_in_view_mode_and_edit_joins_again() {
    let mut server = Server::new();
    let mut app = opened(&mut server);
    mode_intent(&mut app, DocModeIntent::Read);
    flush(&mut app);
    let left = edits(&mut app);
    assert!(
        left.iter().any(|e| matches!(e, EditEffect::Leave { .. })),
        "{left:?}"
    );
    assert!(left.iter().any(|e| matches!(e, EditEffect::CloseLive(_))));
    assert!(left.iter().any(|e| matches!(
        e,
        EditEffect::Join {
            mode: CollabJoinMode::View,
            ..
        }
    )));
    mode_intent(&mut app, DocModeIntent::Edit);
    flush(&mut app);
    assert!(edits(&mut app).iter().any(|e| matches!(
        e,
        EditEffect::Join {
            mode: CollabJoinMode::Edit,
            ..
        }
    )));
}

#[test]
fn a_join_refused_falls_back_to_comment_then_read_only() {
    let mut app = browsing("markdown", "text/markdown");
    open_document(&mut app, DOC);
    flush(&mut app);
    let _join = edits(&mut app);
    let generation = generation_of(&app);
    hear(
        &mut app,
        EditEvent::Joined {
            id: doc_id(),
            generation,
            result: Err(JoinRefusal::Forbidden),
        },
    );
    assert!(edits(&mut app).iter().any(|e| matches!(
        e,
        EditEffect::Join {
            mode: CollabJoinMode::Comment,
            ..
        }
    )));
}

#[test]
fn two_windows_sharing_one_session_converge_through_their_effects() {
    let mut server = Server::new();
    let mut a = opened(&mut server);
    let mut b = opened(&mut server);
    command(
        &mut a,
        &EditCommand::SetKind(BlockKind::Heading { level: 1 }),
    );
    command(&mut b, &EditCommand::SelectAll);
    command(&mut b, &EditCommand::ToggleMark(EditMark::Bold));
    command(&mut a, &EditCommand::InsertTable { rows: 2, cols: 2 });
    let from_a = pump(&mut a, &mut server, &mut [&mut b]);
    let from_b = pump(&mut b, &mut server, &mut [&mut a]);
    assert!(!from_a.is_empty() && !from_b.is_empty());
    let shape = |app: &LiveApp| -> Vec<(BlockKind, Vec<String>, Vec<MarkSpan>)> {
        me(app)
            .doc()
            .blocks()
            .iter()
            .map(|b| {
                let kind = match &b.kind {
                    BlockKind::Row { header, .. } => BlockKind::Row {
                        table: systemprompt_ui_views::components::editor::BlockKey(0),
                        header: *header,
                    },
                    other => other.clone(),
                };
                let marks = b.cells.iter().flat_map(|c| c.marks.clone()).collect();
                (
                    kind,
                    b.cells.iter().map(|c| c.text.clone()).collect(),
                    marks,
                )
            })
            .collect()
    };
    assert_eq!(shape(&a), shape(&b), "both windows show the same document");
    let first = &me(&a).doc().blocks()[0];
    assert_eq!(first.kind, BlockKind::Heading { level: 1 });
    assert_eq!(first.cells[0].marks, [MarkSpan::new(0..5, EditMark::Bold)]);
    assert!(
        me(&a)
            .doc()
            .blocks()
            .iter()
            .any(|b| matches!(b.kind, BlockKind::Row { .. }))
    );
    assert_eq!(server.texts()[0], "hello");
}

#[test]
fn the_joined_document_draws_its_editor_under_the_chrome() {
    let mut server = Server::new();
    let app = opened(&mut server);
    let mut rt = capture::start(app, view::view, BRAND_SCHEME[0], (1200.0, 800.0));
    for _ in 0..120 {
        rt.frame(1.0 / 60.0);
    }
    let keys: Vec<String> = rt
        .elements()
        .into_iter()
        .filter(|e| !e.exiting)
        .filter_map(|e| e.key)
        .collect();
    for key in [
        "doc-editor",
        "doc-edit-body",
        "doc-edit-head",
        "drive-doc-field",
    ] {
        assert!(keys.iter().any(|k| k == key), "{key} is drawn");
    }
}

#[test]
fn download_while_editing_saves_what_the_session_holds() {
    let mut server = Server::new();
    let mut app = opened(&mut server);
    command(
        &mut app,
        &EditCommand::SetKind(BlockKind::Heading { level: 1 }),
    );
    let _sent = edits(&mut app);
    workspace_intent(&mut app, WorkspaceIntent::Download);
    let saved = app
        .take_effects()
        .into_iter()
        .find_map(|e| match e {
            Effect::Platform(PlatformEffect::Save { bytes, .. }) => Some(bytes),
            _ => None,
        })
        .unwrap_or_else(|| panic!("a save"));
    assert_eq!(std::str::from_utf8(&saved).ok(), Some("# hello\n"));
}
