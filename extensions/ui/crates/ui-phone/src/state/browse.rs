//! Moving through the documents' folders and pages, settling a comment,
//! and filtering and paging the past conversations.

use super::{Intent, PhoneState};

impl PhoneState {
    // Why: opens a folder below the one shown.
    pub fn open_folder(&mut self, id: String, name: String) {
        self.folders.push((id.clone(), name));
        self.send(Intent::OpenFolder(Some(id)));
    }

    // Why: back to the folder above; false at the top.
    pub fn folder_up(&mut self) -> bool {
        if self.folders.pop().is_none() {
            return false;
        }
        let above = self.folders.last().map(|(id, _)| id.clone());
        self.send(Intent::OpenFolder(above));
        true
    }

    pub fn more_documents(&mut self) {
        self.send(Intent::MoreDocuments);
    }

    // Why: resolves an open comment or reopens a resolved one; a comment
    // already settling is left to finish.
    pub fn settle_comment(&mut self, id: String) {
        if self.document.settling.contains(&id) {
            return;
        }
        let resolved = self
            .document
            .comments
            .iter()
            .any(|comment| comment.id == id && comment.resolved);
        self.send(if resolved {
            Intent::ReopenComment(id)
        } else {
            Intent::ResolveComment(id)
        });
    }

    // Why: shows only the conversations with `agent`, or every one.
    pub fn filter_history(&mut self, agent: Option<String>) {
        if self.history.agent != agent {
            self.send(Intent::FilterHistory(agent));
        }
    }

    pub fn more_history(&mut self) {
        self.send(Intent::MoreHistory);
    }
}
