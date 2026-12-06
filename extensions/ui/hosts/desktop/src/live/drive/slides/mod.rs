//! A deck opened live from the Drive: its replica, the deck view's state
//! and the collab session, held as one desk the window lends the view.
//!
//! Each slide op the view makes is written into the replica and leaves as a
//! local update through the session; each remote update is read back into
//! the deck. Present and its end go to the window's platform request, and a
//! picture asked for goes out as a [`DeckOut`].

mod deck;
#[cfg(test)]
mod peers_tests;
mod seat;
#[cfg(test)]
mod tests;

pub use deck::{slides, write};
pub use seat::{DeckSeat, slides_access, slides_apply, slides_request};

use systemprompt_identifiers::DocumentNodeId;
use systemprompt_ui_views::components::locale::Locale;
use systemprompt_ui_views::editor::collab::{
    CollabEffect, CollabEvent, CollabJoinAnswer, CollabMode,
};
use systemprompt_ui_views::slides::{DeckPeer, SlideDeck, SlideOp, SlidesAccess, SlidesState};

use super::sheet::{LiveCopy, LiveCopyError, LiveCopyStep};

/// What the open deck asks of the window: a collab effect for the
/// transport, or a picture to pick and upload for a slide.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DeckOut {
    Collab(CollabEffect),
    PickImage { slide: DocumentNodeId },
}

/// A deck open live: its copy, the deck as last read and the view's state.
#[derive(Debug)]
pub struct DeckDesk {
    copy: LiveCopy,
    deck: SlideDeck,
    state: SlidesState,
}

impl DeckDesk {
    #[must_use]
    pub fn open(name: String, locale: Locale, mode: CollabMode, seed: u64) -> Self {
        Self {
            copy: LiveCopy::new(mode, seed),
            deck: SlideDeck {
                name,
                locale,
                editable: false,
                slides: Vec::new(),
                peers: Vec::new(),
            },
            state: SlidesState::default(),
        }
    }

    // Why: who else is in which shape, as the awareness channel last said.
    pub fn set_peers(&mut self, peers: Vec<DeckPeer>) {
        self.deck.peers = peers;
    }

    #[must_use]
    pub const fn deck(&self) -> &SlideDeck {
        &self.deck
    }

    #[must_use]
    pub const fn state(&self) -> &SlidesState {
        &self.state
    }

    #[must_use]
    pub const fn copy(&self) -> &LiveCopy {
        &self.copy
    }

    pub const fn access(&mut self) -> SlidesAccess<'_> {
        SlidesAccess {
            state: &mut self.state,
            deck: &self.deck,
        }
    }

    pub fn start(&mut self, now: u64) -> Result<Vec<DeckOut>, LiveCopyError> {
        let step = self.copy.start(now)?;
        Ok(self.settle(step))
    }

    pub fn joined(
        &mut self,
        now: u64,
        snapshot: Vec<u8>,
        peer: u64,
        answer: CollabJoinAnswer,
    ) -> Result<Vec<DeckOut>, LiveCopyError> {
        let step = self.copy.joined(now, snapshot, peer, answer)?;
        Ok(self.settle(step))
    }

    pub fn hear(&mut self, now: u64, event: CollabEvent) -> Result<Vec<DeckOut>, LiveCopyError> {
        let step = self.copy.hear(now, event)?;
        Ok(self.settle(step))
    }

    // Why: an op naming a slide or shape another person removed is skipped;
    // the deck read back afterwards shows what the document holds.
    pub fn apply(&mut self, now: u64, op: &SlideOp) -> Result<Vec<DeckOut>, LiveCopyError> {
        if let Some(replica) = self.copy.replica_mut()
            && let Err(error) = write(replica, op)
        {
            tracing::warn!(%error, "a slide edit was not written");
        }
        let mut step = self.copy.send(now)?;
        step.changed = true;
        let out = self.settle(step);
        self.state.refresh(&self.deck);
        Ok(out)
    }

    fn settle(&mut self, step: LiveCopyStep) -> Vec<DeckOut> {
        self.deck.editable = self.copy.editable();
        if step.changed
            && let Some(replica) = self.copy.replica()
        {
            self.deck.slides = slides(replica);
            self.state.remote(&self.deck);
        }
        step.effects.into_iter().map(DeckOut::Collab).collect()
    }
}
