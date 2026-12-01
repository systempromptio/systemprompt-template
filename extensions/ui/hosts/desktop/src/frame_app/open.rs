//! The open sessions the sidebar lists at its head, in the order Ctrl+Tab
//! walks them: a session joins the list when it is selected and leaves it
//! when closed, its neighbour taking the view, or Home when none is left.

use systemprompt_engine::store::SessionId;
use systemprompt_harness::client::screen::frame::MainArea;
use systemprompt_ui_views::frame::{FrameIntent, OpenSession};

use super::{Conversation, FrameApp, apply};

impl FrameApp {
    // Why: what the sidebar's open list draws, each by the title and run
    // the project's list holds for it.
    #[must_use]
    pub fn open_sessions(&self) -> Vec<OpenSession> {
        let current = self.current();
        let project = self.titlebar.project.as_ref().map(|p| p.name.clone());
        self.open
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

    pub(super) fn keep_open(&mut self, id: &SessionId) {
        if !self.open.contains(id) {
            self.open.push(id.clone());
        }
    }
}

pub(super) fn home(app: &mut FrameApp) {
    app.frame.main = MainArea::Home;
    app.talk = Conversation::default();
    app.refresh();
}

pub(super) fn close(app: &mut FrameApp, id: &SessionId) {
    let Some(at) = app.open.iter().position(|o| o == id) else {
        return;
    };
    app.open.remove(at);
    if app.current() != Some(id) {
        return;
    }
    let Some(next) = app
        .open
        .get(at.min(app.open.len().saturating_sub(1)))
        .cloned()
    else {
        home(app);
        return;
    };
    apply(app, FrameIntent::SelectSession(next));
}

pub(super) fn keep_only(app: &mut FrameApp, id: &SessionId) {
    app.open.retain(|o| o == id);
}

// Why: one step through the open list, wrapping at either end; from Home
// the first step lands on the first or the last.
pub(super) fn step(app: &mut FrameApp, forward: bool) {
    let n = app.open.len();
    if n == 0 {
        return;
    }
    let at = app
        .current()
        .and_then(|c| app.open.iter().position(|o| o == c));
    let next = match (at, forward) {
        (Some(i), true) => (i + 1) % n,
        (Some(i), false) => (i + n - 1) % n,
        (None, true) => 0,
        (None, false) => n - 1,
    };
    let id = app.open[next].clone();
    apply(app, FrameIntent::SelectSession(id));
}
