//! The open sessions the sidebar lists at its head, drawn from the frame's
//! `OpenSessions` model; a close or a step lands on its neighbour, or Home
//! when none is left.

use systemprompt_harness::client::screen::frame::MainArea;
use systemprompt_ui_views::frame::{FrameIntent, Landing, OpenSession};

use super::{Conversation, FrameApp, apply};

impl FrameApp {
    // Why: what the sidebar's open list draws, each by the title and run
    // the project's list holds for it.
    #[must_use]
    pub fn open_sessions(&self) -> Vec<OpenSession> {
        let current = self.current();
        let project = self.titlebar.project.as_ref().map(|p| p.name.clone());
        self.opened
            .ids()
            .iter()
            .map(|id| {
                let known = self.sessions.iter().find(|k| &k.entry.id == id);
                OpenSession {
                    id: id.clone(),
                    title: known.and_then(|k| k.entry.title.clone()),
                    project: project.clone(),
                    busy: known.is_some_and(|k| k.entry.busy),
                    selected: current == Some(id),
                }
            })
            .collect()
    }
}

pub(super) fn home(app: &mut FrameApp) {
    app.frame.main = MainArea::Home;
    app.talk = Conversation::default();
    app.refresh();
}

pub(super) fn land(app: &mut FrameApp, landing: Landing) {
    match landing {
        Landing::Stay => {},
        Landing::Session(id) => apply(app, FrameIntent::SelectSession(id)),
        Landing::Home => home(app),
    }
}
