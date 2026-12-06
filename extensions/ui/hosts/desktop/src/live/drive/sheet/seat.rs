//! The window's hold on the open workbook: what the sheet view's host calls
//! reach, so the window's `SheetHost` is two lines.

use systemprompt_ui_views::components::locale::Locale;
use systemprompt_ui_views::components::theme::current;
use systemprompt_ui_views::editor::collab::CollabMode;
use systemprompt_ui_views::sheet::{SheetIntent, SheetReport, SheetState};

use super::{SheetDesk, SheetOut, clock};

/// Where the window keeps the open workbook and sends what it asks for.
pub trait SheetSeat: 'static {
    fn sheet_seat(&mut self) -> &mut Option<SheetDesk>;
    fn sheet_out(&mut self, out: SheetOut);
}

// Why: the view is drawn only over an open workbook; a call with none open
// lends an empty, read-only one.
pub fn sheet_state<S: SheetSeat>(app: &mut S) -> &mut SheetState {
    app.sheet_seat().get_or_insert_with(idle).state_mut()
}

#[expect(
    clippy::expect_used,
    reason = "an empty workbook under the engine's fixed locale always opens"
)]
fn idle() -> SheetDesk {
    SheetDesk::open(
        current().tokens(false),
        Locale::default(),
        CollabMode::View,
        0,
    )
    .expect("an empty workbook opens")
}

pub fn sheet_intent<S: SheetSeat>(app: &mut S, intent: SheetIntent) {
    let Some(desk) = app.sheet_seat().as_mut() else {
        return;
    };
    let outs = desk.intent(clock(), intent);
    deliver(app, outs);
}

pub fn sheet_report<S: SheetSeat>(app: &mut S, report: SheetReport) {
    let Some(desk) = app.sheet_seat().as_mut() else {
        return;
    };
    let outs = desk.report(clock(), report);
    deliver(app, outs);
}

// Why: the clipboard's text, read after a Paste asked for it.
pub fn pasted<S: SheetSeat>(app: &mut S, text: &str) {
    let Some(desk) = app.sheet_seat().as_mut() else {
        return;
    };
    let outs = desk.paste(clock(), text);
    deliver(app, outs);
}

fn deliver<S: SheetSeat>(app: &mut S, outs: Result<Vec<SheetOut>, super::SheetDeskError>) {
    match outs {
        Ok(outs) => outs.into_iter().for_each(|out| app.sheet_out(out)),
        Err(error) => tracing::warn!(%error, "the workbook did not take the change"),
    }
}
