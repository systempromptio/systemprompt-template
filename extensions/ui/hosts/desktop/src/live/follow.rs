//! How the composer and the transcript follow a run: the send's phase from
//! the engine's status, the transcript's reply row while a send or a run is
//! going, and a started session taking its tab.

use systemprompt_engine::run::RunStatus;
use systemprompt_models::session::Session;
use systemprompt_ui_views::composer::SendPhase;

use super::{LiveApp, OpenSession, Page};

impl LiveApp {
    // Why: the transcript draws its reply row from the moment a message is
    // sent until the run ends (NF-25), so it is told after every event and
    // every send.
    pub(super) fn follow_busy(&mut self) {
        let sent = matches!(
            self.composer.phase,
            SendPhase::Sending | SendPhase::Streaming
        );
        let running = self.open.as_ref().is_some_and(OpenSession::is_busy);
        self.transcript.busy = self.open.is_some() && (sent || running);
    }

    pub(super) fn follow_status(&mut self, status: &RunStatus) {
        match status {
            RunStatus::Idle if self.composer.is_streaming() => {
                self.composer.phase = SendPhase::Idle;
            },
            RunStatus::Busy | RunStatus::Retry { .. }
                if matches!(self.composer.phase, SendPhase::Idle) =>
            {
                self.composer.phase = SendPhase::Streaming;
            },
            _ => {},
        }
    }

    // Why: the first send of a new session starts it; from then it is a tab
    // like any other, and the page is that session.
    pub(super) fn started(&mut self, session: Session) {
        self.sessions.upsert(session.clone());
        self.opened.select(&session.id);
        self.page = Page::Session;
        let mut open = OpenSession::new(session.id.clone());
        open.session = Some(session);
        open.loaded = true;
        self.open = Some(open);
        self.rebuild();
    }
}
