//! The knowledge base's answers into its state.

use crate::live::KnowledgeUpdate;
use crate::state::PhoneState;

pub(super) fn apply(s: &mut PhoneState, update: KnowledgeUpdate) {
    match update {
        KnowledgeUpdate::Tree(tree) => s.knowledge_tree(&tree),
        KnowledgeUpdate::Read(read) => s.knowledge_read(&read),
        KnowledgeUpdate::Found(found) => s.knowledge_found(&found),
        KnowledgeUpdate::Answered(answer) => s.knowledge_answered(&answer),
        KnowledgeUpdate::Failed(call, why) => s.knowledge_refused(call, Some(why)),
        KnowledgeUpdate::Unoffered(call) => s.knowledge_refused(call, None),
    }
}
