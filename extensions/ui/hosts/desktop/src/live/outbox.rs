//! The effects the live state has queued for the services, taken once per
//! settle after the state has followed what changed.

use super::{Effect, LiveApp, work};

impl LiveApp {
    pub fn push(&mut self, effect: Effect) {
        self.outbox.push(effect);
    }

    pub fn take_effects(&mut self) -> Vec<Effect> {
        self.spread_locale();
        work::follow(self);
        self.follow_publishing();
        self.sync_dock();
        self.follow_route();
        std::mem::take(&mut self.outbox)
    }
}
