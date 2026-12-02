//! Per-session drafts: what the person typed and did not send,
//!
//! kept per session and for the new session, so switching sessions never
//! carries one session's text into another and a relaunch finds each draft
//! where it was left.
//!
//! The composer holds the draft of the open session; the rest wait here and are
//! saved beside the window in the state directory. A file that is missing or
//! unreadable opens with no drafts.

use std::collections::BTreeMap;
use std::io;
use std::path::Path;

use serde::{Deserialize, Serialize};
use systemprompt_engine::store::SessionId;
use systemprompt_ui_views::components::theme::rune::TextEdit;

use super::LiveApp;

// Why: session ids sort in creation order, so past the cap the oldest
// sessions' drafts are the ones dropped; a draft is never unbounded state.
pub const MAX_DRAFTS: usize = 200;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Drafts {
    // Why: the draft of the new session, which has no id until its first send.
    #[serde(default)]
    pub home: String,
    #[serde(default)]
    pub sessions: BTreeMap<String, String>,
}

impl Drafts {
    #[must_use]
    pub fn load(path: &Path) -> Self {
        std::fs::read(path)
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default()
    }

    // Why: a reader never sees a half-written file: it goes to a temporary
    // file beside it that is moved over it.
    pub fn save(&self, path: &Path) -> io::Result<()> {
        let bytes = serde_json::to_vec_pretty(self).map_err(io::Error::other)?;
        let temporary = path.with_extension(format!("{}.tmp", std::process::id()));
        std::fs::write(&temporary, bytes)?;
        std::fs::rename(&temporary, path)
    }

    #[must_use]
    pub fn get(&self, id: Option<&SessionId>) -> &str {
        match id {
            Some(id) => self.sessions.get(id.as_str()).map_or("", String::as_str),
            None => &self.home,
        }
    }

    // Why: blank text is no draft, so an emptied composer leaves no entry.
    pub fn set(&mut self, id: Option<&SessionId>, text: &str) {
        let kept = if text.trim().is_empty() { "" } else { text };
        match id {
            None => kept.clone_into(&mut self.home),
            Some(id) if kept.is_empty() => {
                self.sessions.remove(id.as_str());
            },
            Some(id) => {
                self.sessions
                    .insert(id.as_str().to_owned(), kept.to_owned());
                while self.sessions.len() > MAX_DRAFTS {
                    self.sessions.pop_first();
                }
            },
        }
    }

    // Why: the draft moves into the composer, which then holds the only copy.
    pub fn take(&mut self, id: Option<&SessionId>) -> String {
        match id {
            Some(id) => self.sessions.remove(id.as_str()).unwrap_or_default(),
            None => std::mem::take(&mut self.home),
        }
    }

    pub fn forget(&mut self, id: &SessionId) {
        self.sessions.remove(id.as_str());
    }
}

impl LiveApp {
    // Why: called before the open session changes, so the text in the
    // composer stays with the session it was typed in.
    pub(super) fn stash_draft(&mut self) {
        let id = self.current().cloned();
        let text = self.composer.draft.text.clone();
        self.drafts.set(id.as_ref(), &text);
        self.park_attachments();
    }

    // Why: called once the open session has changed, so the composer shows
    // that session's own draft, or nothing.
    pub(super) fn take_draft(&mut self) {
        let id = self.current().cloned();
        self.composer.draft = TextEdit::new(self.drafts.take(id.as_ref()));
        self.unpark_attachments();
    }

    // Why: what is saved on quit: the drafts waiting here and the one in the
    // composer under the open session.
    #[must_use]
    pub fn drafts_to_save(&self) -> Drafts {
        let mut drafts = self.drafts.clone();
        drafts.set(self.current(), &self.composer.draft.text);
        drafts
    }
}
