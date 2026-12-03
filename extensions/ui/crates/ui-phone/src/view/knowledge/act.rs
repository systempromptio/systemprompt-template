//! What a press on the knowledge pages changes at once, and the intent it
//! queues.

use crate::route::Screen;
use crate::state::PhoneState;
use crate::state::knowledge::{
    PhoneKnowledgeAnswer, PhoneKnowledgeIntent, PhoneKnowledgeLoad, PhoneKnowledgePage,
};

impl PhoneState {
    fn knowledge_send(&mut self, intent: PhoneKnowledgeIntent) {
        self.knowledge.outbox.push(intent);
    }

    // Why: the Documents page opens the knowledge base over itself and reads
    // its tree.
    pub(in crate::view) fn knowledge_enter(&mut self) {
        self.routes.push(Screen::Knowledge);
        self.knowledge_reload();
    }

    pub(super) fn knowledge_reload(&mut self) {
        self.knowledge.load = PhoneKnowledgeLoad::Loading;
        self.knowledge_send(PhoneKnowledgeIntent::Tree);
    }

    pub(super) fn knowledge_drill(&mut self, id: String) {
        self.knowledge.trail.push(id);
    }

    pub(super) fn knowledge_up(&mut self) {
        self.knowledge.trail.pop();
    }

    pub(super) fn knowledge_open(&mut self, id: String) {
        self.knowledge.page = PhoneKnowledgePage {
            id: Some(id.clone()),
            load: PhoneKnowledgeLoad::Loading,
            ..PhoneKnowledgePage::default()
        };
        self.routes.push(Screen::KnowledgeDocument(id.clone()));
        self.knowledge_send(PhoneKnowledgeIntent::Open {
            document: id,
            lang: None,
        });
    }

    pub(super) fn knowledge_language(&mut self, index: usize) {
        let page = &self.knowledge.page;
        let (Some(id), Some(lang)) = (page.id.clone(), page.langs.get(index).cloned()) else {
            return;
        };
        if lang == page.lang {
            return;
        }
        self.knowledge.page.load = PhoneKnowledgeLoad::Loading;
        self.knowledge_send(PhoneKnowledgeIntent::Open {
            document: id,
            lang: Some(lang),
        });
    }

    // Why: one submit runs the search and asks for an answer beside it.
    pub(super) fn knowledge_search(&mut self) {
        let query = self.knowledge.query.text.trim().to_owned();
        if query.is_empty() {
            return;
        }
        self.knowledge.searched = PhoneKnowledgeLoad::Loading;
        self.knowledge.answer = PhoneKnowledgeAnswer::Asking;
        self.knowledge_send(PhoneKnowledgeIntent::Search(query.clone()));
        self.knowledge_send(PhoneKnowledgeIntent::Ask(query));
    }
}
