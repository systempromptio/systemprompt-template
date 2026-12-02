//! The switch at the head of the centre: a section's own view there, or the
//! conversation there with the section moved to the pane beside it.

use systemprompt_ui_views::frame::work::{DestinationView, SectionMode, WorkIntent, WorkSubject};

use super::super::{LiveApp, Page};
use super::{centre, destination_of, follow, intents, work};

fn detail_of(subject: &WorkSubject, view: DestinationView) -> bool {
    !matches!(subject, WorkSubject::Destination(_)) && destination_of(subject) == Some(view)
}

// Why: the section's own view takes the centre, so the pane keeps only a
// detail of that section: its list would be drawn twice, and another
// section's subject is not what the person is looking at. The Drive's
// document moves to the centre with it; without one in the pane (or its
// drawer) the centre is the browser.
fn show_native(app: &mut LiveApp, view: DestinationView) {
    let current = app.work.pane.current();
    let listed = matches!(current, Some(WorkSubject::Destination(_)));
    let document = matches!(current, Some(WorkSubject::Document { .. }));
    let drawer = matches!(current, Some(WorkSubject::DocumentSide { .. }));
    let related = current.is_some_and(|subject| detail_of(subject, view));
    let moved = view == DestinationView::Drive && document;
    if view == DestinationView::Drive && !document && !(drawer && app.drive.open.is_some()) {
        app.drive.open = None;
    }
    let stale = moved || (drawer && app.drive.open.is_none());
    if listed || stale {
        app.work.pane.close();
    }
    if (!related || stale) && app.work.side.open {
        intents::set_pane(app, false);
    }
    app.page = Page::Section(view);
    intents::read_destination(app, view);
    follow(app);
}

// Why: the conversation takes the centre and the section moves to the
// pane, on the detail it already shows or else on its list.
fn show_chat(app: &mut LiveApp, view: DestinationView) {
    let centred = centre::document(app)
        .filter(|_| view == DestinationView::Drive)
        .map(|open| WorkSubject::Document {
            id: open.id.to_string(),
            title: open.name.clone(),
        });
    app.page = Page::Session;
    if let Some(subject) = centred {
        work(app, WorkIntent::Open(subject));
        return;
    }
    let related = app
        .work
        .pane
        .current()
        .is_some_and(|subject| destination_of(subject) == Some(view));
    if related {
        if !app.work.side.open {
            intents::set_pane(app, true);
        }
        follow(app);
    } else {
        work(app, WorkIntent::Open(WorkSubject::Destination(view)));
    }
}

pub fn show_section(app: &mut LiveApp, view: DestinationView, mode: SectionMode) {
    match mode {
        SectionMode::Native => show_native(app, view),
        SectionMode::Chat => show_chat(app, view),
    }
}
