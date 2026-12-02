//! Seeds for the working pane and the three columns:
//!
//! the sidebar, the conversation and the pane in each combination of open
//! sides, the pane empty, the Drive's list, the launch plan under its proposed
//! changes, one artifact of each kind, the session's details and the subject
//! chip.

use systemprompt_ui_views::frame::FrameIntent;
use systemprompt_ui_views::frame::work::{WorkIntent, WorkSubject};

use super::seed::{opened, session_id};
use super::{FrameApp, apply, fixtures};

fn work(mut app: FrameApp, intent: WorkIntent) -> FrameApp {
    apply(&mut app, FrameIntent::Work(intent));
    app
}

fn subject(app: FrameApp, subject: WorkSubject) -> FrameApp {
    work(app, WorkIntent::Open(subject))
}

// Why: a side is hidden at Compact by the drawer, which starts shut there.
fn without_sidebar(app: FrameApp) -> FrameApp {
    if app.compact() {
        return app;
    }
    work(app, WorkIntent::ToggleSidebar)
}

// Why: the Drive opened from the sidebar shows its list in the pane, beside
// the open session and the sidebar.
pub fn three_columns() -> FrameApp {
    let mut app = opened();
    apply(&mut app, FrameIntent::OpenDestination("drive".to_owned()));
    app
}

pub fn sidebar_only() -> FrameApp {
    opened()
}

pub fn pane_only() -> FrameApp {
    without_sidebar(three_columns())
}

pub fn pane_empty() -> FrameApp {
    work(opened(), WorkIntent::TogglePane)
}

pub fn document() -> FrameApp {
    let doc = WorkSubject::Document {
        id: fixtures::DOCUMENT.to_owned(),
        title: fixtures::DOCUMENT_TITLE.to_owned(),
    };
    subject(opened(), doc)
}

// Why: Accept all has settled both proposals; the document stays in the
// pane and the conversation stays bound to it, named over the composer.
pub fn chip() -> FrameApp {
    let id = fixtures::DOCUMENT.to_owned();
    work(document(), WorkIntent::AcceptAllProposals { document: id })
}

fn artifact(id: &str) -> FrameApp {
    let app = opened();
    let title = app
        .work
        .artifact(id)
        .map(|a| a.title.clone())
        .unwrap_or_default();
    let shown = WorkSubject::Artifact {
        id: id.to_owned(),
        title,
    };
    subject(app, shown)
}

pub fn artifact_table() -> FrameApp {
    artifact(fixtures::TABLE)
}

pub fn artifact_chart() -> FrameApp {
    artifact(fixtures::CHART)
}

pub fn artifact_list() -> FrameApp {
    artifact(fixtures::LIST)
}

pub fn artifact_text() -> FrameApp {
    artifact(fixtures::TEXT)
}

pub fn artifact_form() -> FrameApp {
    artifact(fixtures::FORM)
}

// Why: the change summary in the header opens the session's details, a
// place to look that binds nothing; at Compact it is a pushed page.
pub fn details() -> FrameApp {
    let session = session_id(1);
    subject(opened(), WorkSubject::SessionDetails { session })
}
