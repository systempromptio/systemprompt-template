//! A workbook joined to the collab transport: cell edits, sheets and the
//! clipboard reach the replica and remote changes reach the grid.

use systemprompt_drive::collab::LiveReplica;
use systemprompt_drive::collab::sheet::LiveCellWrite;
use systemprompt_identifiers::{DocumentEditSessionId, DocumentNodeId};
use systemprompt_ui_views::components::locale::Locale;
use systemprompt_ui_views::components::theme::current;
use systemprompt_ui_views::editor::collab::{
    CollabAccess, CollabEffect, CollabEvent, CollabJoinAnswer, CollabLiveSignal, CollabMode,
    FLUSH_MS,
};
use systemprompt_ui_views::sheet::{
    NumberFormat, SheetAccess, SheetEdit, SheetHost, SheetIntent, SheetReport, SheetState,
};

use super::{SheetDesk, SheetOut, SheetSeat, pasted, sheet_state, write};

fn seed() -> (Vec<u8>, DocumentNodeId) {
    let mut origin = LiveReplica::open(&[], 7).unwrap();
    let id = origin.add_sheet("Budget").unwrap();
    origin.take_update().unwrap();
    (origin.snapshot().unwrap(), id)
}

fn joined(snapshot: &[u8], session: &DocumentEditSessionId) -> SheetDesk {
    let t = current().tokens(false);
    let mut desk = SheetDesk::open(t, Locale::En, CollabMode::Edit, 3).unwrap();
    let out = desk.start(0).unwrap();
    assert_eq!(
        out,
        vec![SheetOut::Collab(CollabEffect::Join(CollabMode::Edit))]
    );
    assert_eq!(desk.state().access(), SheetAccess::View);
    let answer = CollabJoinAnswer {
        session: session.clone(),
        seq: 0,
        level: CollabAccess::Edit,
    };
    desk.joined(0, snapshot.to_vec(), 11, answer).unwrap();
    desk
}

fn pushed(out: &[SheetOut]) -> Vec<Vec<u8>> {
    out.iter()
        .filter_map(|o| match o {
            SheetOut::Collab(CollabEffect::Push { update, .. }) => Some(update.clone()),
            _ => None,
        })
        .collect()
}

// Why: the session coalesces a run of edits and posts once the flush is due.
fn flushed(desk: &mut SheetDesk, at: u64) -> Vec<u8> {
    let out = desk.hear(at + FLUSH_MS, CollabEvent::Tick).unwrap();
    pushed(&out).pop().unwrap()
}

#[test]
fn an_edited_cell_is_written_and_its_push_leaves_after_the_flush() {
    let (snapshot, _) = seed();
    let session = DocumentEditSessionId::generate();
    let mut desk = joined(&snapshot, &session);
    assert_eq!(desk.state().access(), SheetAccess::Edit);
    let out = desk.paste(10, "42").unwrap();
    assert!(out.contains(&SheetOut::Collab(CollabEffect::Wake(10 + FLUSH_MS))));
    assert_eq!(desk.state().pages()[0].input(0, 0), "42");
    let update = flushed(&mut desk, 10);
    let other = LiveReplica::open(&snapshot, 12).unwrap();
    other.apply_update(&update).unwrap();
    assert_eq!(other.read_sheets()[0].cells[&(0, 0)].input, "42");
}

#[test]
fn a_remote_cell_arrives_in_the_grid() {
    let (snapshot, sheet) = seed();
    let session = DocumentEditSessionId::generate();
    let mut desk = joined(&snapshot, &session);
    let mut other = LiveReplica::open(&snapshot, 12).unwrap();
    let cell = LiveCellWrite {
        row: 1,
        col: 2,
        value: "=1+1".to_owned(),
    };
    other.write_cells(&sheet, &[cell]).unwrap();
    let update = other.take_update().unwrap().unwrap();
    let signal = CollabLiveSignal::Update {
        session,
        seq: 1,
        update,
    };
    desk.hear(5, CollabEvent::Live(signal)).unwrap();
    assert_eq!(desk.state().pages()[0].input(1, 2), "=1+1");
}

#[test]
fn an_added_sheet_and_a_remote_rename_reach_the_tabs() {
    let (snapshot, sheet) = seed();
    let session = DocumentEditSessionId::generate();
    let mut desk = joined(&snapshot, &session);
    desk.intent(1, SheetIntent::AddSheet).unwrap();
    assert_eq!(desk.state().pages().len(), 2);
    let update = flushed(&mut desk, 1);
    let mut other = LiveReplica::open(&snapshot, 12).unwrap();
    other.apply_update(&update).unwrap();
    assert_eq!(other.read_sheets().len(), 2);
    let rename = SheetEdit::RenameSheet {
        sheet,
        name: "Plan".to_owned(),
    };
    write(&mut other, &rename).unwrap();
    let update = other.take_update().unwrap().unwrap();
    let signal = CollabLiveSignal::Update {
        session,
        seq: 1,
        update,
    };
    desk.hear(200, CollabEvent::Live(signal)).unwrap();
    assert_eq!(desk.state().sheet_name(0), "Plan");
}

#[test]
fn a_format_a_moved_and_a_deleted_sheet_are_written() {
    let (snapshot, sheet) = seed();
    let session = DocumentEditSessionId::generate();
    let mut desk = joined(&snapshot, &session);
    desk.paste(1, "0.5").unwrap();
    desk.intent(2, SheetIntent::Format(NumberFormat::Percent))
        .unwrap();
    let held = desk.copy().replica().unwrap().read_sheets();
    assert_eq!(held[0].cells[&(0, 0)].fmt.as_deref(), Some("0.00%"));
    desk.intent(3, SheetIntent::AddSheet).unwrap();
    let mut replica =
        LiveReplica::open(&desk.copy().replica().unwrap().snapshot().unwrap(), 13).unwrap();
    let move_first = SheetEdit::MoveSheet {
        sheet: sheet.clone(),
        to: 1,
    };
    write(&mut replica, &move_first).unwrap();
    assert_eq!(replica.read_sheets()[1].id, sheet);
    write(&mut replica, &SheetEdit::DeleteSheet { sheet }).unwrap();
    assert_eq!(replica.read_sheets().len(), 1);
    desk.intent(4, SheetIntent::DeleteSheet).unwrap();
    assert_eq!(desk.copy().replica().unwrap().read_sheets().len(), 1);
}

#[derive(Default)]
struct Window {
    sheet: Option<SheetDesk>,
    outs: Vec<SheetOut>,
}

impl SheetSeat for Window {
    fn sheet_seat(&mut self) -> &mut Option<SheetDesk> {
        &mut self.sheet
    }

    fn sheet_out(&mut self, out: SheetOut) {
        self.outs.push(out);
    }
}

impl SheetHost for Window {
    fn sheet(&mut self) -> &mut SheetState {
        sheet_state(self)
    }

    fn sheet_intent(&mut self, intent: SheetIntent) {
        super::sheet_intent(self, intent);
    }

    fn sheet_report(&mut self, report: SheetReport) {
        super::sheet_report(self, report);
    }
}

#[test]
fn copy_and_paste_go_through_the_window_clipboard() {
    let (snapshot, _) = seed();
    let session = DocumentEditSessionId::generate();
    let mut window = Window {
        sheet: Some(joined(&snapshot, &session)),
        ..Window::default()
    };
    window.sheet_intent(SheetIntent::Paste);
    assert_eq!(window.outs, vec![SheetOut::ReadClipboard]);
    pasted(&mut window, "7");
    window.sheet_intent(SheetIntent::Copy);
    assert_eq!(window.outs.last(), Some(&SheetOut::Copy("7".to_owned())));
    assert!(
        window
            .outs
            .iter()
            .any(|o| matches!(o, SheetOut::Collab(CollabEffect::Wake(_))))
    );
}

#[test]
fn with_no_workbook_open_the_view_reads_an_empty_one() {
    let mut window = Window::default();
    assert_eq!(window.sheet().access(), SheetAccess::View);
    window.sheet_intent(SheetIntent::AddSheet);
    assert_eq!(window.outs, Vec::<SheetOut>::new());
}
