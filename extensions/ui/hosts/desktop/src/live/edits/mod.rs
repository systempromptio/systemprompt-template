//! A session's edits through the engine.
//!
//! Its changed files, read with `Engine::diff` whenever the store's diff
//! summary for the open session moves, are listed in the details panel, each
//! opening its diff as a page. A settled user message can be reverted to after
//! a confirmation; while the session stays reverted its review takes the
//! composer's place and offers Restore (`Engine::unrevert`), and the engine
//! makes the revert final on the next prompt. The revert link
//! (`headless::deeplink`) takes the same path. A session is renamed through
//! `Store::set_title`; the engine's generated title only fills a title that is
//! still empty, so a person's name stands.

pub mod proposals;
pub mod run;
pub mod view;

use std::num::NonZeroUsize;

use systemprompt_engine::store::{MessageId, SessionId};
use systemprompt_engine::workspace::FileDiff;
use systemprompt_models::session::DiffSummary;
use systemprompt_ui_views::components::theme::rune::TextEdit;
use systemprompt_ui_views::frame::{ChangedFile, DiffPage};

use super::{Effect, LiveApp, toasts};

pub use run::{EditKind, EditsEffect, EditsEvent};

/// The open session's changed files and diff page, the revert and rename
/// waiting on the person, and a revert link waiting on its session's read.
#[derive(Debug, Default)]
pub struct Edits {
    pub changes: Option<(SessionId, Vec<FileDiff>)>,
    read_for: Option<(SessionId, DiffSummary)>,
    pub diff: Option<(SessionId, DiffPage)>,
    pub confirm_revert: Option<(SessionId, MessageId)>,
    pub renaming: Option<SessionId>,
    pub name: TextEdit,
    pub revert_link: Option<(SessionId, Option<NonZeroUsize>)>,
}

fn shown_path(file: &FileDiff) -> String {
    file.path.to_string_lossy().replace('\\', "/")
}

impl LiveApp {
    #[must_use]
    pub fn changed_files(&self) -> Option<Vec<ChangedFile>> {
        let (id, files) = self.edits.changes.as_ref()?;
        if self.current() != Some(id) {
            return None;
        }
        Some(
            files
                .iter()
                .map(|file| ChangedFile {
                    path: shown_path(file),
                    added: file.additions,
                    removed: file.deletions,
                })
                .collect(),
        )
    }

    // Why: the files are read again only when the store's summary for the
    // open session moves (a step that wrote a file, a revert), not per token.
    pub(super) fn follow_changes(&mut self) {
        let Some((id, summary)) = self
            .open
            .as_ref()
            .and_then(|o| o.session.as_ref().map(|s| (o.id.clone(), s.summary)))
        else {
            return;
        };
        let read = Some((id.clone(), summary));
        if self.edits.read_for == read {
            return;
        }
        self.edits.read_for = read;
        self.push(Effect::Edits(EditsEffect::ReadChanges(id)));
    }

    pub(super) fn open_change(&mut self, path: &str) {
        let Some(id) = self.current().cloned() else {
            return;
        };
        let found = self
            .edits
            .changes
            .as_ref()
            .filter(|(of, _)| *of == id)
            .and_then(|(_, files)| files.iter().find(|file| shown_path(file) == path))
            .map(|file| DiffPage::new(path, &file.patch, file.binary));
        if let Some(page) = found {
            self.edits.diff = Some((id, page));
        }
    }

    pub(super) fn close_change(&mut self) {
        self.edits.diff = None;
    }

    pub(super) fn expand_fold(&mut self, fold: usize) {
        if let Some((_, page)) = self.edits.diff.as_mut() {
            page.expand(fold);
        }
    }

    // Why: the working pane draws the diff only on the session it was
    // opened from.
    #[must_use]
    pub fn diff_page(&self) -> Option<&DiffPage> {
        let (id, page) = self.edits.diff.as_ref()?;
        (self.current() == Some(id)).then_some(page)
    }

    #[must_use]
    pub fn is_reverted(&self) -> bool {
        self.open
            .as_ref()
            .and_then(|o| o.session.as_ref())
            .is_some_and(|s| s.revert.is_some())
    }

    // Why: the engine refuses a revert while a run goes, so none is asked.
    pub(super) fn ask_revert(&mut self, message: &str) {
        let Some(open) = self.open.as_ref().filter(|o| !o.is_busy()) else {
            return;
        };
        let found = open
            .visible()
            .iter()
            .find(|m| m.message.id().as_str() == message && m.message.as_user().is_some())
            .map(|m| m.message.id().clone());
        if let Some(found) = found {
            self.edits.confirm_revert = Some((open.id.clone(), found));
        }
    }

    pub(super) fn confirm_revert(&mut self) {
        if let Some((id, message)) = self.edits.confirm_revert.take() {
            self.edits.diff = None;
            self.push(Effect::Edits(EditsEffect::Revert { id, message }));
        }
    }

    pub(super) fn cancel_revert(&mut self) {
        self.edits.confirm_revert = None;
    }

    pub(super) fn unrevert(&mut self) {
        if !self.is_reverted() {
            return;
        }
        if let Some(id) = self.current().cloned() {
            self.edits.diff = None;
            self.push(Effect::Edits(EditsEffect::Unrevert(id)));
        }
    }

    pub(super) fn start_rename(&mut self, id: SessionId) {
        let title = self
            .sessions
            .get(&id)
            .map(|s| s.title.clone())
            .unwrap_or_default();
        self.edits.name = TextEdit::new(title);
        self.edits.renaming = Some(id);
    }

    // Why: an empty name keeps the dialog open; an unchanged one closes it
    // with nothing sent.
    pub(super) fn confirm_rename(&mut self) {
        let title = self.edits.name.text.trim().to_owned();
        if title.is_empty() {
            return;
        }
        let Some(id) = self.edits.renaming.take() else {
            return;
        };
        if self.sessions.get(&id).is_some_and(|s| s.title == title) {
            return;
        }
        self.push(Effect::Edits(EditsEffect::Rename { id, title }));
    }

    pub(super) fn cancel_rename(&mut self) {
        self.edits.renaming = None;
    }

    // Why: the link opens the session as a saved session's link does, and
    // asks the confirmation once the session's messages are read.
    pub(super) fn revert_link(&mut self, session: SessionId, prompt: Option<NonZeroUsize>) {
        self.edits.revert_link = Some((session.clone(), prompt));
        if self.live {
            self.select(session);
        } else {
            self.restore = Some(session);
        }
        self.resolve_revert_link();
    }

    // Why: the link's prompt is counted from 1 over the person's own
    // prompts; with none named it is the last.
    pub(super) fn resolve_revert_link(&mut self) {
        let Some((id, prompt)) = self.edits.revert_link.clone() else {
            return;
        };
        let Some(open) = self.open.as_ref().filter(|o| o.id == id && o.loaded) else {
            return;
        };
        self.edits.revert_link = None;
        let prompts: Vec<&MessageId> = open
            .visible()
            .iter()
            .filter(|m| m.message.as_user().is_some_and(|user| !user.system))
            .map(|m| m.message.id())
            .collect();
        let at = prompt.map_or_else(|| prompts.last(), |n| prompts.get(n.get() - 1));
        if let Some(message) = at.copied().cloned() {
            self.edits.confirm_revert = Some((id, message));
        } else {
            tracing::info!("a revert link named a prompt the session does not have");
        }
    }

    pub(super) fn on_edits(&mut self, event: EditsEvent) {
        match event {
            EditsEvent::Changes {
                id,
                result: Ok(files),
            } => {
                self.refresh_diff(&id, &files);
                self.edits.changes = Some((id, files));
            },
            EditsEvent::Changes {
                id,
                result: Err(cause),
            } => {
                tracing::debug!(session = ?id, %cause, "the session's changed files were not read");
            },
            // Why: a restore the engine refused rolls the review back with
            // its cause, where the person pressed it.
            EditsEvent::Done {
                id,
                kind: EditKind::Unrevert,
                result: Err(cause),
            } => {
                let review = self
                    .dock
                    .review()
                    .filter(|r| r.session == id.as_str())
                    .map(|r| r.id.clone());
                match review {
                    Some(review) => {
                        self.dock.refuse(review.as_str(), cause.to_string());
                    },
                    None => self.session_failed(&id, toasts::RESTORE_FAILED, cause.to_string()),
                }
            },
            EditsEvent::Done {
                id,
                kind,
                result: Err(cause),
            } => {
                let title = match kind {
                    EditKind::Revert => toasts::REVERT_FAILED,
                    EditKind::Unrevert => toasts::RESTORE_FAILED,
                    EditKind::Rename => toasts::RENAME_FAILED,
                };
                self.session_failed(&id, title, cause.to_string());
            },
            EditsEvent::Done { result: Ok(()), .. } => {},
        }
    }

    // Why: an open diff follows its file as the session changes it, and
    // closes once the file matches its base again.
    fn refresh_diff(&mut self, id: &SessionId, files: &[FileDiff]) {
        let Some(path) = self
            .edits
            .diff
            .as_ref()
            .filter(|(of, _)| of == id)
            .map(|(_, page)| page.path.clone())
        else {
            return;
        };
        self.edits.diff = files
            .iter()
            .find(|file| shown_path(file) == path)
            .map(|file| {
                (
                    id.clone(),
                    DiffPage::new(path.clone(), &file.patch, file.binary),
                )
            });
    }
}
