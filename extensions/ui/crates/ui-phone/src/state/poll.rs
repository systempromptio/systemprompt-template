//! The poll at the start of every frame (and after every handler): the
//! minute turning, the client's snapshots into the models, queued intents to
//! the client, and announcements to the screen reader.

use std::mem::take;

use chrono::Utc;
use systemprompt_ui_components::theme::rune::{LiveRegion, Tx};

use super::{Intent, PhoneState};
use crate::{bind, clock};

impl PhoneState {
    pub fn poll(&mut self, tx: &mut Tx) -> bool {
        let mut changed = false;
        let mut minute_turned = false;
        if !self.fixed_clock {
            let now = Utc::now();
            minute_turned = !clock::same_minute(now, self.now);
            changed |= minute_turned;
            self.now = now;
            if minute_turned {
                bind::hear_inbox(self);
                bind::hear_approvals(self);
                bind::hear_sessions(self);
            }
        }
        if let Some(client) = self.client.clone() {
            for update in client.drain() {
                bind::apply(self, update);
                changed = true;
            }
        }
        self.refresh_settings();
        if !self.library.outbox.is_empty() {
            let asked = take(&mut self.library.outbox);
            self.outbox.extend(asked.into_iter().map(Intent::Library));
        }
        if !self.knowledge.outbox.is_empty() {
            let asked = take(&mut self.knowledge.outbox);
            self.outbox.extend(asked.into_iter().map(Intent::Knowledge));
        }
        if let Some(text) = self.copying.take() {
            tx.copy(text);
        }
        changed |= self.follow_transcript();
        changed |= self.poll_remote();
        changed |= self.overlay.tick(tx);
        changed |= self.follow_scheduled(minute_turned);
        if !self.outbox.is_empty() {
            let queued = take(&mut self.outbox);
            match &self.client {
                Some(client) => queued.into_iter().for_each(|intent| client.act(intent)),
                None => self.sent.extend(queued),
            }
            changed = true;
        }
        for words in take(&mut self.announcements) {
            tx.announce(words, LiveRegion::Polite);
        }
        changed
    }
}

impl std::fmt::Debug for PhoneState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PhoneState")
            .field("viewport", &self.viewport)
            .field("routes", &self.routes)
            .field("admitted", &self.admitted)
            .finish_non_exhaustive()
    }
}
