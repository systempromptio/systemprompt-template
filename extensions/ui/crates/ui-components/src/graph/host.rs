//! How a graph reaches its caller: a way to its state in the caller's, and
//! the selection told once the state holds it.

use std::rc::Rc;

use super::GraphState;

/// What a graph tells its caller.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum GraphIntent {
    Select(String),
    Clear,
    Expand(String),
    Collapse(String),
    Focus(String),
    ClearFocus,
}

type OnIntent<S> = Rc<dyn Fn(&mut S, GraphIntent)>;

/// What the graph calls: `access` reaches its state in the caller's, and
/// `intent` hears each selection after the state holds it.
pub struct GraphHost<S> {
    pub access: fn(&mut S) -> &mut GraphState,
    intent: OnIntent<S>,
}

crate::opaque_debug!(GraphHost<S>; S);

impl<S> Clone for GraphHost<S> {
    fn clone(&self) -> Self {
        Self {
            access: self.access,
            intent: Rc::clone(&self.intent),
        }
    }
}

impl<S> GraphHost<S> {
    pub fn new(
        access: fn(&mut S) -> &mut GraphState,
        intent: impl Fn(&mut S, GraphIntent) + 'static,
    ) -> Self {
        Self {
            access,
            intent: Rc::new(intent),
        }
    }

    pub fn send(&self, state: &mut S, intent: GraphIntent) {
        (self.intent)(state, intent);
    }

    pub(super) fn let_go(&self, state: &mut S) -> bool {
        let had = (self.access)(state).clear_selection();
        if had {
            self.send(state, GraphIntent::Clear);
        }
        had
    }
}
