//! [`WorkBindings`]: the subject each engine session is bound to.
//!
//! Copyright (c) systemprompt.io — Business Source License 1.1.
//! See <https://systemprompt.io> for licensing details.

use std::collections::HashMap;
use std::sync::Arc;

use parking_lot::RwLock;
use systemprompt_identifiers::engine::SessionId;
use systemprompt_identifiers::{DocumentId, DocumentRevisionId};
use systemprompt_models::work::WorkContext;

/// One [`WorkContext`] per engine session. Cheap to clone; every clone sees
/// the same bindings.
#[derive(Debug, Clone, Default)]
pub struct WorkBindings {
    bound: Arc<RwLock<HashMap<SessionId, WorkContext>>>,
}

impl WorkBindings {
    pub fn bind(&self, session: &SessionId, work: Option<WorkContext>) {
        let mut bound = self.bound.write();
        match work {
            Some(work) => {
                bound.insert(session.clone(), work);
            },
            None => {
                bound.remove(session);
            },
        }
    }

    #[must_use]
    pub fn get(&self, session: &SessionId) -> Option<WorkContext> {
        self.bound.read().get(session).cloned()
    }

    #[must_use]
    pub fn document(
        &self,
        session: &SessionId,
    ) -> Option<(DocumentId, Option<DocumentRevisionId>)> {
        self.bound
            .read()
            .get(session)?
            .document()
            .map(|(id, revision)| (id.clone(), revision.cloned()))
    }
}

pub fn bind_work(bindings: &WorkBindings, session: &SessionId, work: Option<WorkContext>) {
    bindings.bind(session, work);
}
