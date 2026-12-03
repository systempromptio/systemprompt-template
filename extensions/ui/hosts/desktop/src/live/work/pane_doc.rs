//! A document held in the working pane moved to the Drive: the Drive
//! takes the centre with the document open, and the pane lets it go.

use systemprompt_ui_views::frame::work::{DestinationView, WorkIntent, WorkSubject};

use super::super::LiveApp;
use super::{open_destination, work};

pub fn open_in_drive(app: &mut LiveApp) {
    open_destination(app, DestinationView::Drive);
    if matches!(app.work.pane.current(), Some(WorkSubject::Document { .. })) {
        work(app, WorkIntent::Close);
    }
}
