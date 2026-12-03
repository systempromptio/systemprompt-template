//! [`FakeKnowledge`]: the knowledge routes answered in memory.
//!
//! It keeps spaces, documents, variants with their revisions, grants and
//! files, and answers as an instance would: a save names the revision it was
//! edited from and is refused with [`KnowledgeClientError::RevisionConflict`]
//! when the variant moved on, a document cannot be moved under itself, a
//! reader below `write` is refused writes with `knowledge_forbidden` and one
//! below `manage` grant changes, and a level of `none` hides everything as
//! `knowledge_not_found`. Search matches words of titles and bodies on text
//! alone; an answer cites the first hit or reports none found.
//! [`FakeKnowledge::refuse_next`] makes the next call fail with a chosen
//! refusal, and [`FakeKnowledge::calls`] lists the calls made, for host tests.

mod api;
mod ops;
mod search;
mod store;

use std::sync::{Mutex, MutexGuard, PoisonError};

use crate::KnowledgeLevel;
use crate::exchange::KnowledgePerson;
use systemprompt_identifiers::UserId;

use super::{KnowledgeClientError, KnowledgeClientResult};
pub use store::FakeStore;

/// A refusal [`FakeKnowledge::refuse_next`] makes the next call answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FakeRefusal {
    pub status: u16,
    pub key: &'static str,
}

/// The knowledge routes in memory, for view and host tests.
#[derive(Debug)]
pub struct FakeKnowledge {
    user: UserId,
    level: Mutex<KnowledgeLevel>,
    store: Mutex<FakeStore>,
    refusal: Mutex<Option<FakeRefusal>>,
    calls: Mutex<Vec<&'static str>>,
}

impl Default for FakeKnowledge {
    fn default() -> Self {
        Self::new(UserId::new("fake-knowledge-user"))
    }
}

fn locked<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

impl FakeKnowledge {
    #[must_use]
    pub fn new(user: UserId) -> Self {
        Self {
            user,
            level: Mutex::new(KnowledgeLevel::Manage),
            store: Mutex::new(FakeStore::default()),
            refusal: Mutex::new(None),
            calls: Mutex::new(Vec::new()),
        }
    }

    #[must_use]
    pub const fn user(&self) -> &UserId {
        &self.user
    }

    pub fn set_level(&self, level: KnowledgeLevel) {
        *locked(&self.level) = level;
    }

    pub fn refuse_next(&self, status: u16, key: &'static str) {
        *locked(&self.refusal) = Some(FakeRefusal { status, key });
    }

    pub fn add_person(&self, person: KnowledgePerson) {
        locked(&self.store).people.push(person);
    }

    #[must_use]
    pub fn calls(&self) -> Vec<&'static str> {
        locked(&self.calls).clone()
    }

    pub fn inspect<T>(&self, read: impl FnOnce(&FakeStore) -> T) -> T {
        read(&locked(&self.store))
    }

    fn with<T>(
        &self,
        call: &'static str,
        needs: KnowledgeLevel,
        run: impl FnOnce(&mut FakeStore, KnowledgeLevel) -> KnowledgeClientResult<T>,
    ) -> KnowledgeClientResult<T> {
        locked(&self.calls).push(call);
        let refusal = locked(&self.refusal).take();
        if let Some(refusal) = refusal {
            return Err(KnowledgeClientError::refused(
                refusal.status,
                refusal.key,
                refusal.key,
            ));
        }
        let level = self.level();
        if level == KnowledgeLevel::NoAccess {
            return Err(not_found());
        }
        if level < needs {
            return Err(KnowledgeClientError::refused(
                403,
                "knowledge_forbidden",
                "you may not do this here",
            ));
        }
        run(&mut locked(&self.store), level)
    }

    fn level(&self) -> KnowledgeLevel {
        *locked(&self.level)
    }
}

pub(super) fn not_found() -> KnowledgeClientError {
    KnowledgeClientError::refused(
        404,
        "knowledge_not_found",
        "no such space, document, variant or file",
    )
}

pub(super) fn invalid(key: &'static str, message: impl Into<String>) -> KnowledgeClientError {
    KnowledgeClientError::refused(422, key, message)
}
