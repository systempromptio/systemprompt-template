//! Presence on the open desks: a deck cursor the channel relays reaches the
//! slide view's peers on the shape holding its paragraph, this person's own
//! echo is left out, a selected shape posts this person's caret on the
//! throttle, and a sheet cursor reaches the grid as a selected range.

use chrono::DateTime;
use systemprompt_drive::collab::LiveReplica;
use systemprompt_identifiers::{DocumentEditSessionId, DocumentId, DocumentNodeId, UserId};
use systemprompt_models::documents::{
    AwarenessCursor, AwarenessMode, AwarenessState, DocumentAwarenessEvent,
};
use systemprompt_ui_views::components::locale::Locale;
use systemprompt_ui_views::editor::collab::{CollabAccess, CollabJoinAnswer, CollabMode};
use systemprompt_ui_views::sheet::GridRange;
use systemprompt_ui_views::slides::{DeckPeer, SlidesIntent, dispatch};
use systemprompt_ui_views::transcript::RowRef;

use super::DeckDesk;
use crate::live::drive::edit::{EditEffect, desk_heard, desk_moved};
use crate::live::drive::sheet::SheetDesk;
use crate::live::{Effect, LiveApp, Start};

const ME: &str = "me";
const DOC: &str = "0b1c2d3e-4f5a-4b6c-8d7e-9f0a1b2c3d4e";

fn answer() -> CollabJoinAnswer {
    CollabJoinAnswer {
        session: DocumentEditSessionId::generate(),
        seq: 0,
        level: CollabAccess::Edit,
    }
}

fn app_with_deck() -> LiveApp {
    let mut origin = LiveReplica::open(&[], 7).unwrap();
    origin.insert_slide(0, "Plan", "Points").unwrap();
    origin.take_update().unwrap();
    let snapshot = origin.snapshot().unwrap();
    let mut desk = DeckDesk::open("Deck".to_owned(), Locale::En, CollabMode::Edit, 3);
    desk.start(0).unwrap();
    desk.joined(0, snapshot, 11, answer()).unwrap();
    let mut app = LiveApp::new(Start::default());
    app.take_effects();
    app.drive.actions.me = Some(UserId::new(ME));
    app.drive.ui.desks.deck = Some(desk);
    app
}

fn said(user: &str, cursor: AwarenessCursor) -> DocumentAwarenessEvent {
    DocumentAwarenessEvent {
        document_id: DocumentId::try_new(DOC).unwrap(),
        user_id: UserId::new(user),
        display_name: user.to_owned(),
        state: AwarenessState {
            session_id: None,
            color: "tone-1".to_owned(),
            mode: AwarenessMode::Editing,
            cursor: Some(cursor),
            selection: Vec::new(),
            viewport: None,
            agent: None,
        },
        expires_at: DateTime::default(),
    }
}

fn title(app: &LiveApp) -> (DocumentNodeId, DocumentNodeId) {
    let deck = app.drive.ui.desks.deck.as_ref().unwrap().deck();
    let shape = &deck.slides[0].shapes[0];
    (shape.id.clone(), shape.paragraphs[0].id.clone())
}

#[test]
fn a_relayed_deck_cursor_reaches_the_slide_view_on_the_shape_holding_it() {
    let mut app = app_with_deck();
    let (shape, para) = title(&app);
    let at = AwarenessCursor {
        block: para,
        anchor: String::new(),
        head: String::new(),
    };
    desk_heard(&mut app, said("me", at.clone()));
    assert!(
        app.drive
            .ui
            .desks
            .deck
            .as_ref()
            .unwrap()
            .deck()
            .peers
            .is_empty()
    );
    desk_heard(&mut app, said("ana", at));
    let peers = &app.drive.ui.desks.deck.as_ref().unwrap().deck().peers;
    assert_eq!(
        peers,
        &vec![DeckPeer {
            name: "ana".to_owned(),
            shape,
            agent: false,
        }]
    );
}

#[test]
fn a_selected_shape_posts_this_person_s_caret_on_its_first_paragraph() {
    let mut app = app_with_deck();
    let (shape, para) = title(&app);
    dispatch(
        &mut app,
        &SlidesIntent::SelectShape(RowRef(shape.to_string())),
    );
    app.take_effects();
    desk_moved(&mut app, DocumentId::try_new(DOC).unwrap());
    let posted: Vec<AwarenessCursor> = app
        .take_effects()
        .into_iter()
        .filter_map(|e| match e {
            Effect::DriveEdit(EditEffect::Cursor { cursor, .. }) => Some(cursor),
            _ => None,
        })
        .collect();
    assert_eq!(posted.len(), 1);
    assert_eq!(posted[0].block, para);
    assert!(!posted[0].head.is_empty());
}

#[test]
fn a_relayed_sheet_cursor_reaches_the_grid_as_a_selected_range() {
    let mut origin = LiveReplica::open(&[], 7).unwrap();
    let sheet = origin.add_sheet("Budget").unwrap();
    origin.take_update().unwrap();
    let snapshot = origin.snapshot().unwrap();
    let t = systemprompt_ui_views::components::theme::current().tokens(false);
    let mut desk = SheetDesk::open(t, Locale::En, CollabMode::Edit, 3).unwrap();
    desk.start(0).unwrap();
    desk.joined(0, snapshot, 11, answer()).unwrap();
    let mut app = LiveApp::new(Start::default());
    app.drive.actions.me = Some(UserId::new(ME));
    app.drive.ui.desks.sheet = Some(desk);
    let at = AwarenessCursor {
        block: sheet,
        anchor: "@1,1".to_owned(),
        head: "@2,3".to_owned(),
    };
    desk_heard(&mut app, said("ana", at));
    let peers = app.drive.ui.desks.sheet.as_ref().unwrap().state().peers();
    assert_eq!(peers.len(), 1);
    assert_eq!(
        peers[0].range,
        GridRange {
            top: 1,
            left: 1,
            bottom: 2,
            right: 3,
        }
    );
}
