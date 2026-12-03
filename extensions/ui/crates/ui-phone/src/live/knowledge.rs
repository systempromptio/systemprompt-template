//! The knowledge base's requests. The phone's client (`systemprompt-mobile`)
//! has no knowledge call and hands out no bearer token for core's knowledge
//! client, so each request is answered as not offered.

use std::sync::Arc;

use systemprompt_models::knowledge::exchange::{
    KnowledgeAnswer, KnowledgeDocumentRead, KnowledgeSearchResults, KnowledgeTree,
};

use super::{Inner, Update};
use crate::state::knowledge::{PhoneKnowledgeCall, PhoneKnowledgeIntent};

/// What a knowledge request answered, on its way to the UI thread.
#[derive(Debug, Clone)]
pub enum KnowledgeUpdate {
    Tree(Box<KnowledgeTree>),
    Read(Box<KnowledgeDocumentRead>),
    Found(Box<KnowledgeSearchResults>),
    Answered(Box<KnowledgeAnswer>),
    Failed(PhoneKnowledgeCall, String),
    Unoffered(PhoneKnowledgeCall),
}

// Why: owed to core's mobile client: a knowledge slice with tree, read,
// search and answer calls. Until it lands every request says so.
pub(super) fn run(inner: &Arc<Inner>, intent: &PhoneKnowledgeIntent) {
    let call = match intent {
        PhoneKnowledgeIntent::Tree => PhoneKnowledgeCall::Tree,
        PhoneKnowledgeIntent::Open { .. } => PhoneKnowledgeCall::Open,
        PhoneKnowledgeIntent::Search(_) => PhoneKnowledgeCall::Search,
        PhoneKnowledgeIntent::Ask(_) => PhoneKnowledgeCall::Ask,
    };
    inner.push(Update::Knowledge(KnowledgeUpdate::Unoffered(call)));
}
