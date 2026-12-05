//! The local record of what each chat kept: the document each kept artifact
//! became, its title, whether it is pinned and the revision last written, with
//! the instance context the chat's Keep created. One file for every chat, the
//! oldest chats dropped past [`MAX_CHATS`].

use std::collections::BTreeMap;
use std::io;
use std::path::Path;

use serde::{Deserialize, Serialize};

use super::super::super::paths::write_whole;

pub(crate) const MAX_CHATS: usize = 200;
pub(crate) const FILE: &str = "kept-artifacts.json";

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq)]
pub(crate) struct KeptBook {
    pub sessions: BTreeMap<String, ChatKept>,
    // Why: the order chats were last written in, oldest first, for the cap.
    #[serde(default)]
    pub touched: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq)]
pub(crate) struct ChatKept {
    pub context: Option<String>,
    pub items: Vec<KeptRecord>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub(crate) struct KeptRecord {
    pub document: String,
    pub artifact: Option<String>,
    pub title: String,
    pub pinned: bool,
    pub revision: Option<String>,
}

impl ChatKept {
    #[must_use]
    pub(crate) fn by_document(&self, document: &str) -> Option<&KeptRecord> {
        self.items.iter().find(|r| r.document == document)
    }

    #[must_use]
    pub(crate) fn by_artifact(&self, artifact: &str) -> Option<&KeptRecord> {
        self.items
            .iter()
            .find(|r| r.artifact.as_deref() == Some(artifact))
    }

    // Why: a record for the same document is replaced in place, so a pin
    // survives a rewrite.
    pub(crate) fn upsert(&mut self, record: KeptRecord) {
        match self
            .items
            .iter_mut()
            .find(|r| r.document == record.document)
        {
            Some(found) => {
                found.title = record.title;
                found.revision = record.revision.or_else(|| found.revision.take());
                if record.artifact.is_some() {
                    found.artifact = record.artifact;
                }
            },
            None => self.items.push(record),
        }
    }

    pub(crate) fn set_pinned(&mut self, document: &str, pinned: bool) -> bool {
        self.items
            .iter_mut()
            .find(|r| r.document == document)
            .is_some_and(|r| {
                r.pinned = pinned;
                true
            })
    }
}

impl KeptBook {
    #[must_use]
    pub(crate) fn chat(&self, session: &str) -> Option<&ChatKept> {
        self.sessions.get(session)
    }

    pub(crate) fn chat_mut(&mut self, session: &str) -> &mut ChatKept {
        self.touched.retain(|s| s != session);
        self.touched.push(session.to_owned());
        while self.touched.len() > MAX_CHATS {
            let oldest = self.touched.remove(0);
            self.sessions.remove(&oldest);
        }
        self.sessions.entry(session.to_owned()).or_default()
    }

    // Why: what this window changed before the file was read wins over the
    // file, chat by chat.
    pub(crate) fn merge_under(&mut self, mut file: Self) {
        for (session, chat) in std::mem::take(&mut self.sessions) {
            file.touched.retain(|s| s != &session);
            file.touched.push(session.clone());
            file.sessions.insert(session, chat);
        }
        *self = file;
    }
}

#[must_use]
pub(crate) fn load(path: &Path) -> KeptBook {
    std::fs::read(path)
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or_default()
}

pub(crate) fn save(path: &Path, book: &KeptBook) -> io::Result<()> {
    let bytes = serde_json::to_vec_pretty(book).map_err(io::Error::other)?;
    write_whole(path, &bytes)
}
