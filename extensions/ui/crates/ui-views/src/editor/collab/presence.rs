//! The presence avatars: who has the document open, in what mode and, for
//! the ones with a caret, where.
//!
//! The page says it is here on a 20 s heartbeat (core expires a silent
//! viewer) and rereads the list every minute, since core sends no event when
//! a viewer expires. While a session holds edit or comment mode the beat
//! repeats that mode: a beat saying viewing would demote the session.

use systemprompt_identifiers::UserId;

use systemprompt_drive::collab::session::PresenceMode;

pub const HEARTBEAT_MS: u64 = 20_000;
pub const REREAD_MS: u64 = 60_000;

/// Who drives a presence row: the page itself, or an assistant for its person.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CollabSource {
    Web,
    Assistant,
}

/// One row of the document's presence.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CollabEditor {
    pub user: UserId,
    pub name: String,
    pub mode: PresenceMode,
    pub source: CollabSource,
}

/// What the presence asks the host to do now, and when to tick it next.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CollabPresenceEffect {
    pub beat: Option<PresenceMode>,
    pub reread: bool,
    pub wake: u64,
}

/// One avatar as the bar draws it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CollabFace {
    pub row: String,
    pub user: UserId,
    pub name: String,
    pub mode: PresenceMode,
    pub assistant: bool,
    pub place: Option<String>,
}

/// The presence list and its two timers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CollabPresence {
    editors: Vec<CollabEditor>,
    held: PresenceMode,
    beat_at: u64,
    read_at: u64,
}

impl CollabPresence {
    #[must_use]
    pub const fn start(now: u64) -> (Self, CollabPresenceEffect) {
        let me = Self {
            editors: Vec::new(),
            held: PresenceMode::Viewing,
            beat_at: now + HEARTBEAT_MS,
            read_at: now + REREAD_MS,
        };
        let first = CollabPresenceEffect {
            beat: Some(PresenceMode::Viewing),
            reread: true,
            wake: me.beat_at,
        };
        (me, first)
    }

    // Why: the session's `Announce`; the next beat repeats it.
    pub const fn hold(&mut self, mode: PresenceMode) {
        self.held = mode;
    }

    pub fn arrived(&mut self, editor: CollabEditor) {
        let same = |e: &CollabEditor| e.user == editor.user && e.source == editor.source;
        if let Some(row) = self.editors.iter_mut().find(|e| same(e)) {
            *row = editor;
            return;
        }
        self.editors.push(editor);
    }

    pub fn reread(&mut self, editors: Vec<CollabEditor>) {
        self.editors = editors;
    }

    pub fn tick(&mut self, now: u64) -> CollabPresenceEffect {
        let beat = (now >= self.beat_at).then(|| {
            self.beat_at = now + HEARTBEAT_MS;
            self.held
        });
        let reread = now >= self.read_at;
        if reread {
            self.read_at = now + REREAD_MS;
        }
        CollabPresenceEffect {
            beat,
            reread,
            wake: self.beat_at.min(self.read_at),
        }
    }

    #[must_use]
    pub fn editors(&self) -> &[CollabEditor] {
        &self.editors
    }

    // Why: `place` names where a person's caret is (the block's words), from
    // the awareness roster; a person with no caret has no place.
    pub fn faces(&self, place: impl Fn(&UserId) -> Option<String>) -> Vec<CollabFace> {
        self.editors
            .iter()
            .map(|e| {
                let assistant = e.source == CollabSource::Assistant;
                let suffix = if assistant { "|assistant" } else { "" };
                CollabFace {
                    row: format!("{}{suffix}", e.user.as_str()),
                    user: e.user.clone(),
                    name: e.name.clone(),
                    mode: e.mode,
                    assistant,
                    place: place(&e.user),
                }
            })
            .collect()
    }
}
