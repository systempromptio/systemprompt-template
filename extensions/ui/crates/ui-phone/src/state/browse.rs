//! Filtering and paging the past conversations.

use super::{Intent, PhoneState};

impl PhoneState {
    // Why: shows only the conversations with `agent`, or every one.
    pub fn filter_history(&mut self, agent: Option<String>) {
        if self.history.agent != agent {
            self.send(Intent::FilterHistory(agent));
        }
    }

    pub fn more_history(&mut self) {
        self.send(Intent::MoreHistory);
    }
}
