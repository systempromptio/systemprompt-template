// The Drive test host: the page, the search text, the size it is drawn at
// and the intents a press sent. Opening a folder or a document changes the
// page the way the host's state would, so motion and focus can be watched.

use systemprompt_ui_views::components::theme::rune::{Cx, El, TextEdit, row};
use systemprompt_ui_views::components::theme::{Embedded, Tokens};
use systemprompt_ui_views::drive::{
    DriveHost, DriveIntent, DrivePage, DriveRead, drive_page, drive_preview,
};
use systemprompt_ui_views::frame::SizeClass;

use crate::views_support::fixture::{self, entries, markdown, opened};
use crate::views_support::tokens;

pub(crate) struct DriveApp {
    pub brand: Embedded,
    pub dark: bool,
    pub size: SizeClass,
    pub page: DrivePage,
    pub search: TextEdit,
    pub open: Vec<&'static str>,
    pub intents: Vec<DriveIntent>,
}

impl DriveApp {
    pub(crate) fn new(brand: Embedded, dark: bool, size: SizeClass) -> Self {
        Self {
            brand,
            dark,
            size,
            page: fixture::drive(DriveRead::Ready),
            search: TextEdit::default(),
            open: vec!["contracts"],
            intents: Vec::new(),
        }
    }

    pub(crate) fn tokens(&self) -> &'static Tokens {
        tokens(self.brand, self.dark)
    }
}

fn toggle(app: &mut DriveApp, id: &str) {
    if let Some(at) = app.open.iter().position(|o| *o == id) {
        app.open.remove(at);
    } else if let Some(node) = fixture::NODES.iter().find(|n| n.id == id) {
        app.open.push(node.id);
    }
    app.page.entries = entries(&opened(&app.open));
    app.page.version += 1;
}

pub(crate) fn apply(app: &mut DriveApp, intent: DriveIntent) {
    app.intents.push(intent.clone());
    match intent {
        DriveIntent::ToggleFolder(id) => toggle(app, id.as_str()),
        DriveIntent::Open(id) => {
            let folder = fixture::NODES
                .iter()
                .any(|n| n.id == id.as_str() && n.kind.is_folder());
            if folder {
                toggle(app, id.as_str());
            } else {
                app.page.selected = Some(id.clone());
                app.page.preview = Some(fixture::preview(id.as_str(), markdown()));
            }
        },
        DriveIntent::ToggleSyncIssues => app.page.issues_open = !app.page.issues_open,
        DriveIntent::ClosePreview => {
            app.page.selected = None;
            app.page.preview = None;
        },
        _ => {},
    }
}

pub(crate) const HOST: DriveHost<DriveApp> = DriveHost {
    read: |a| &a.page,
    search: |a| &mut a.search,
    send: apply,
};

// Why: the preview stands beside the page in a slot of its own, as the
// inspector does at Wide, so the row and the preview header are in one
// tree. The slot is always there, so the page keeps its width
// (the frame's own pane motion is the frame's tests' to check).
pub(crate) fn view(app: &DriveApp, _: &mut Cx<DriveApp>) -> El {
    let t = app.tokens();
    // Why: at Compact the preview is a page of its own over the list, as
    // the host pushes it.
    if let (true, Some(preview)) = (app.size.is_compact(), &app.page.preview) {
        return row()
            .key("host")
            .w_full()
            .h_full()
            .child(drive_preview(t, preview, app.size, apply));
    }
    let width = if app.size.is_compact() { 0.0 } else { 360.0 };
    let slot = row().key("inspector-slot").w(width).h_full();
    let slot = match &app.page.preview {
        Some(preview) => slot.child(drive_preview(t, preview, app.size, apply)),
        None => slot,
    };
    row()
        .key("host")
        .w_full()
        .h_full()
        .child(row().key("main").grow(1.0).h_full().child(drive_page(
            t,
            &app.page,
            &app.search,
            HOST,
            app.size,
        )))
        .child(slot)
}
