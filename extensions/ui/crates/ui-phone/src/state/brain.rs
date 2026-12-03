//! The phone as the host of the Brain section: it lends the section's
//! state, shows the open fact on a page pushed over the list, and hands
//! every request to the client as an intent.

use systemprompt_ui_sections::brain::{self, BrainIntent, BrainPort, BrainRequest, BrainState};
use systemprompt_ui_sections::row::RowRef;

use super::{Intent, PhoneState};
use crate::route::Screen;

impl BrainPort for PhoneState {
    fn brain(&mut self) -> &mut BrainState {
        &mut self.brain
    }

    fn request(&mut self, request: BrainRequest) {
        match &request {
            BrainRequest::Open(at) => self.routes.push(Screen::Fact(at.0.clone())),
            // Why: the section closed the fact itself (it was erased), so
            // its page leaves with it; after a back the page is already gone.
            BrainRequest::Close => {
                if matches!(self.routes.top(), Screen::Fact(_)) {
                    self.routes.back();
                }
            },
            _ => {},
        }
        self.send(Intent::Brain(request));
    }
}

impl PhoneState {
    // Why: a press in the Brain, handed to its section.
    pub fn brain_intent(&mut self, intent: BrainIntent) {
        brain::dispatch(self, intent);
    }

    // Why: a fact a link names opens once the read lists it; until then the
    // list stands.
    pub fn open_fact(&mut self, id: String) {
        self.brain_intent(BrainIntent::Open(RowRef(id)));
    }

    // Why: back puts away what stands over the page before it leaves it.
    pub(super) fn brain_back(&mut self) -> bool {
        let over = self.brain.over.is_some();
        if over {
            self.brain_intent(BrainIntent::Dismiss);
        }
        over
    }
}
