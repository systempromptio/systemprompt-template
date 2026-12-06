//! Who else has the open workbook or deck, and where: each awareness event
//! the live channel relays goes into the desk's roster and is read back as
//! the sheet's boxes on the cells each person selected, or as their name on
//! the shape their caret is in; and this person's own place, posted on the
//! text editor's throttle (at once, and once more after the last move).
//!
//! A sheet cursor names the sheet as its block and its anchor and head
//! cells as `<rowId>:<colId>` (`@row,col` past the replica's last line),
//! as the web workspace writes them, so a row someone else inserts moves the
//! box with the cell it marked. A deck cursor is a caret at the start of the
//! first paragraph of the selected shape, and a peer's caret marks the shape
//! holding its paragraph.

use std::time::Duration;

use systemprompt_drive::collab::LiveReplica;
use systemprompt_drive::collab::sheet::LiveSheet;
use systemprompt_identifiers::{DocumentEditSessionId, DocumentId, DocumentNodeId};
use systemprompt_models::documents::{AwarenessCursor, DocumentAwarenessEvent};
use systemprompt_ui_views::editor::collab::{CollabPeer, CollabRoster, CollabThrottle};
use systemprompt_ui_views::sheet::{GridPos, GridRange, GridSelection, SheetPeer};
use systemprompt_ui_views::slides::{DeckPeer, DeckShape, SlideDeck};

use super::super::super::{Effect, LiveApp};
use super::super::sheet::clock;
use super::{EditEffect, follow, wire};

// Why: where this person is, cheap to compare, so the cursor is built and
// posted only when it moved.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Place {
    Cells(DocumentNodeId, GridSelection),
    Shape(DocumentNodeId),
}

/// The open desk's roster and the pace of this person's own posts.
#[derive(Debug, Default)]
pub struct DeskPresence {
    roster: Option<CollabRoster>,
    throttle: CollabThrottle,
    place: Option<Place>,
    posted: Option<AwarenessCursor>,
}

fn encode(sheet: Option<&LiveSheet>, at: GridPos) -> String {
    match sheet.and_then(|s| Some((s.rows.get(at.row)?, s.cols.get(at.col)?))) {
        Some((row, col)) => format!("{row}:{col}"),
        None => format!("@{},{}", at.row, at.col),
    }
}

fn decode(sheet: &LiveSheet, value: &str) -> Option<GridPos> {
    if let Some(place) = value.strip_prefix('@') {
        let (row, col) = place.split_once(',')?;
        return Some(GridPos {
            row: row.parse().ok()?,
            col: col.parse().ok()?,
        });
    }
    let (row, col) = value.split_once(':')?;
    Some(GridPos {
        row: sheet.rows.iter().position(|r| r == row)?,
        col: sheet.cols.iter().position(|c| c == col)?,
    })
}

fn sheet_peers(replica: &LiveReplica, peers: &[&CollabPeer]) -> Vec<SheetPeer> {
    let sheets = replica.read_sheets();
    peers
        .iter()
        .filter_map(|p| {
            let cursor = p.state.cursor.as_ref()?;
            let sheet = sheets.iter().find(|s| s.id == cursor.block)?;
            let a = decode(sheet, &cursor.anchor)?;
            let h = decode(sheet, &cursor.head).unwrap_or(a);
            Some(SheetPeer {
                key: p.key.row(),
                name: p.state.name.clone(),
                sheet: sheet.id.clone(),
                range: GridRange {
                    top: a.row.min(h.row),
                    left: a.col.min(h.col),
                    bottom: a.row.max(h.row),
                    right: a.col.max(h.col),
                },
                agent: p.is_agent(),
            })
        })
        .collect()
}

fn shape<'a>(deck: &'a SlideDeck, block: &DocumentNodeId) -> Option<&'a DeckShape> {
    deck.slides
        .iter()
        .flat_map(|s| &s.shapes)
        .find(|sh| &sh.id == block || sh.paragraphs.iter().any(|para| &para.id == block))
}

fn deck_peers(deck: &SlideDeck, peers: &[&CollabPeer]) -> Vec<DeckPeer> {
    peers
        .iter()
        .filter_map(|p| {
            let held = shape(deck, &p.state.cursor.as_ref()?.block)?;
            Some(DeckPeer {
                name: p.state.name.clone(),
                shape: held.id.clone(),
                agent: p.is_agent(),
            })
        })
        .collect()
}

fn refresh(app: &mut LiveApp, now: u64) {
    let desks = &mut app.drive.ui.desks;
    let peers: Vec<&CollabPeer> = desks
        .presence
        .roster
        .as_ref()
        .map(|r| r.visible(now))
        .unwrap_or_default();
    if let Some(desk) = desks.sheet.as_mut() {
        let found = desk
            .copy()
            .replica()
            .map(|r| sheet_peers(r, &peers))
            .unwrap_or_default();
        desk.state_mut().set_peers(found);
    } else if let Some(desk) = desks.deck.as_mut() {
        let found = deck_peers(desk.deck(), &peers);
        desk.set_peers(found);
    }
}

// Why: the channel relays this window's own state back too; the roster
// leaves this person out by the id the instance stamps on them.
pub fn desk_heard(app: &mut LiveApp, said: DocumentAwarenessEvent) {
    let me = follow::me(app);
    let now = clock();
    let (key, state) = wire::peer(said);
    app.drive
        .ui
        .desks
        .presence
        .roster
        .get_or_insert_with(|| CollabRoster::new(me))
        .receive(now, key, state);
    refresh(app, now);
}

fn place(app: &LiveApp) -> Option<Place> {
    let desks = &app.drive.ui.desks;
    if let Some(desk) = desks.sheet.as_ref() {
        let state = desk.state();
        let page = state.pages().get(state.active())?;
        return Some(Place::Cells(page.id.clone(), state.selection()));
    }
    let selected = desks.deck.as_ref()?.state().selected()?;
    Some(Place::Shape(selected.clone()))
}

fn session(app: &LiveApp) -> Option<DocumentEditSessionId> {
    let desks = &app.drive.ui.desks;
    let copy = match (desks.sheet.as_ref(), desks.deck.as_ref()) {
        (Some(desk), _) => desk.copy(),
        (None, Some(desk)) => desk.copy(),
        (None, None) => return None,
    };
    copy.session().session().cloned()
}

fn cursor(app: &LiveApp, place: &Place) -> Option<AwarenessCursor> {
    let desks = &app.drive.ui.desks;
    match place {
        Place::Cells(sheet, sel) => {
            let desk = desks.sheet.as_ref()?;
            let sheets = desk.copy().replica().map(LiveReplica::read_sheets);
            let live = sheets
                .as_ref()
                .and_then(|all| all.iter().find(|s| &s.id == sheet));
            Some(AwarenessCursor {
                block: sheet.clone(),
                anchor: encode(live, sel.anchor),
                head: encode(live, sel.head),
            })
        },
        Place::Shape(id) => {
            let desk = desks.deck.as_ref()?;
            let para = shape(desk.deck(), id)?.paragraphs.first()?;
            let token = desk.copy().replica()?.cursor_token(&para.id, 0)?;
            Some(AwarenessCursor {
                block: para.id.clone(),
                anchor: token.clone(),
                head: token,
            })
        },
    }
}

fn post(app: &mut LiveApp, id: DocumentId) {
    let Some(place) = app.drive.ui.desks.presence.place.clone() else {
        return;
    };
    let (Some(cursor), Some(session)) = (cursor(app, &place), session(app)) else {
        return;
    };
    let presence = &mut app.drive.ui.desks.presence;
    if presence.posted.as_ref() == Some(&cursor) {
        return;
    }
    presence.posted = Some(cursor.clone());
    app.push(Effect::DriveEdit(EditEffect::Cursor {
        id,
        session,
        cursor,
    }));
}

// Why: run after every change; a place moved before the join is taken is
// posted on the first change after it, read as it is then.
pub fn desk_moved(app: &mut LiveApp, id: DocumentId) {
    let now = clock();
    let lapsed = app
        .drive
        .ui
        .desks
        .presence
        .roster
        .as_mut()
        .is_some_and(|r| r.expire(now));
    if lapsed {
        refresh(app, now);
    }
    let here = place(app);
    if here.is_none() || here == app.drive.ui.desks.presence.place || session(app).is_none() {
        return;
    }
    let desks = &mut app.drive.ui.desks;
    desks.presence.place = here;
    let (now_post, wake) = desks.presence.throttle.moved(now);
    let generation = desks.generation;
    app.push(Effect::DriveEdit(EditEffect::Wake {
        id: id.clone(),
        at: wake,
        after: Duration::from_millis(wake.saturating_sub(now)),
        probe: false,
        generation,
    }));
    if now_post {
        post(app, id);
    }
}

pub fn desk_due(app: &mut LiveApp, id: DocumentId) {
    if app.drive.ui.desks.presence.throttle.due(clock()) {
        post(app, id);
    }
}
