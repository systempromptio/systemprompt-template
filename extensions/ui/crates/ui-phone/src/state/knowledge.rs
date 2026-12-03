//! The phone as the host of the knowledge section: it lends the section's
//! state, shows the open page pushed over the list, and hands every request
//! to the client as an intent.

use systemprompt_ui_sections::knowledge::{
    self, KnowledgeIntent, KnowledgePort, KnowledgeRequest, KnowledgeState,
};

use super::{Intent, PhoneState};
use crate::route::Screen;

impl KnowledgePort for PhoneState {
    fn knowledge(&mut self) -> &mut KnowledgeState {
        &mut self.knowledge
    }

    fn request(&mut self, request: KnowledgeRequest) {
        match &request {
            // Why: a page read in another language is already on screen.
            KnowledgeRequest::Read { document, .. } => {
                let page = Screen::KnowledgeDocument(document.0.clone());
                if self.routes.top() != &page {
                    self.routes.push(page);
                }
            },
            // Why: the section closed the page itself (it went to the bin),
            // so its page leaves with it; after a back it is already gone.
            KnowledgeRequest::Close => {
                if matches!(self.routes.top(), Screen::KnowledgeDocument(_)) {
                    self.routes.back();
                }
            },
            _ => {},
        }
        self.send(Intent::Knowledge(request));
    }
}

impl PhoneState {
    // Why: a press in the knowledge base, handed to its section.
    pub fn knowledge_intent(&mut self, intent: KnowledgeIntent) {
        knowledge::dispatch(self, intent);
    }

    // Why: Documents opens the knowledge base over itself and reads its tree.
    pub fn knowledge_enter(&mut self) {
        self.routes.push(Screen::Knowledge);
        knowledge::enter(self, self.locale);
    }

    // Why: a page the section opened without a read (one just created) is
    // shown as any other.
    pub(crate) fn follow_knowledge(&mut self) {
        let Some(open) = self.knowledge.opened.as_ref() else {
            return;
        };
        let page = Screen::KnowledgeDocument(open.id.0.clone());
        let shown = matches!(
            self.routes.top(),
            Screen::Knowledge | Screen::KnowledgeDocument(_)
        );
        if shown && self.routes.top() != &page {
            self.routes.push(page);
        }
    }

    // Why: back puts away what stands over the page before it leaves it.
    pub(super) fn knowledge_back(&mut self) -> bool {
        let over = self.knowledge.over.is_some();
        if over {
            self.knowledge_intent(KnowledgeIntent::Dismiss);
        }
        over
    }
}
