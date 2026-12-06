//! Which cards ask the Drive for their picture, and when: at most two asks
//! at once, each given eight seconds; a card answered with none (a
//! placeholder, an error, a silence) asks again fifteen seconds later, three
//! times at most, and is then left alone for the revision; the cards off
//! screen ask only once every card on screen has its answer, one at a time.

use std::time::{Duration, Instant};

use super::ThumbKey;

pub const ASK_LIMIT: usize = 2;
pub const ASK_TIMEOUT: Duration = Duration::from_secs(8);
pub const RETRY_AFTER: Duration = Duration::from_secs(15);
pub const RETRY_TIMES: u32 = 3;

// Why: a card's key and whether it is on screen now.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Card {
    pub key: ThumbKey,
    pub shown: bool,
}

#[derive(Debug, Clone)]
struct Open {
    key: ThumbKey,
    since: Instant,
}

#[derive(Debug, Clone)]
struct Missed {
    key: ThumbKey,
    times: u32,
    at: Instant,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Want {
    Settled,
    Flying,
    Later,
    Now,
}

// Why: the asks in flight and the cards that came back with none.
#[derive(Debug, Clone, Default)]
pub struct Asks {
    open: Vec<Open>,
    missed: Vec<Missed>,
}

impl Asks {
    fn want(&self, key: &ThumbKey, now: Instant, kept: &impl Fn(&ThumbKey) -> bool) -> Want {
        if kept(key) {
            return Want::Settled;
        }
        if self.open.iter().any(|o| &o.key == key) {
            return Want::Flying;
        }
        match self.missed.iter().find(|m| &m.key == key) {
            None => Want::Now,
            Some(m) if m.times > RETRY_TIMES => Want::Settled,
            Some(m) if now.saturating_duration_since(m.at) >= RETRY_AFTER => Want::Now,
            Some(_) => Want::Later,
        }
    }

    // Why: an ask that outran its time counts as a miss; its late answer,
    // if one comes, is still taken.
    pub fn expire(&mut self, now: Instant) {
        let late: Vec<ThumbKey> = self
            .open
            .iter()
            .filter(|o| now.saturating_duration_since(o.since) >= ASK_TIMEOUT)
            .map(|o| o.key.clone())
            .collect();
        for key in late {
            self.missed(&key, now);
        }
    }

    pub fn answered(&mut self, key: &ThumbKey) {
        self.open.retain(|o| &o.key != key);
        self.missed.retain(|m| &m.key != key);
    }

    pub fn missed(&mut self, key: &ThumbKey, now: Instant) {
        self.open.retain(|o| &o.key != key);
        match self.missed.iter_mut().find(|m| &m.key == key) {
            Some(m) => {
                m.times += 1;
                m.at = now;
            },
            None => self.missed.push(Missed {
                key: key.clone(),
                times: 1,
                at: now,
            }),
        }
    }

    // Why: the agent wrote to the document, so what could not be drawn of
    // it may draw now.
    pub fn forget(&mut self, document: &str) {
        self.open.retain(|o| o.key.document != document);
        self.missed.retain(|m| m.key.document != document);
    }

    #[must_use]
    pub const fn flying(&self) -> usize {
        self.open.len()
    }

    // Why: the keys to ask now, in the order the cards stand, each recorded
    // as in flight.
    pub fn next(
        &mut self,
        now: Instant,
        cards: &[Card],
        kept: impl Fn(&ThumbKey) -> bool,
    ) -> Vec<ThumbKey> {
        self.expire(now);
        let mut free = ASK_LIMIT.saturating_sub(self.open.len());
        let screen_busy = cards
            .iter()
            .filter(|c| c.shown)
            .any(|c| matches!(self.want(&c.key, now, &kept), Want::Flying | Want::Now));
        let mut asked = Vec::new();
        for card in cards.iter().filter(|c| c.shown) {
            if free == 0 {
                break;
            }
            if self.want(&card.key, now, &kept) == Want::Now {
                self.start(&card.key, now);
                asked.push(card.key.clone());
                free -= 1;
            }
        }
        if screen_busy || !self.open.is_empty() {
            return asked;
        }
        let idle = cards
            .iter()
            .filter(|c| !c.shown)
            .find(|c| self.want(&c.key, now, &kept) == Want::Now);
        if let Some(card) = idle {
            self.start(&card.key, now);
            asked.push(card.key.clone());
        }
        asked
    }

    fn start(&mut self, key: &ThumbKey, now: Instant) {
        self.open.push(Open {
            key: key.clone(),
            since: now,
        });
    }

    // Why: how long until a retry falls due or an ask runs out of time, so
    // the host wakes once for it.
    #[must_use]
    pub fn wake_in(&self, now: Instant) -> Option<Duration> {
        let timeouts = self
            .open
            .iter()
            .map(|o| ASK_TIMEOUT.saturating_sub(now.saturating_duration_since(o.since)));
        let retries = self
            .missed
            .iter()
            .filter(|m| m.times <= RETRY_TIMES)
            .filter(|m| !self.open.iter().any(|o| o.key == m.key))
            .map(|m| RETRY_AFTER.saturating_sub(now.saturating_duration_since(m.at)));
        timeouts.chain(retries).min()
    }
}

#[cfg(test)]
mod tests;
