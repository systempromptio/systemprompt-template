//! What the overlay layer keeps between frames: the toasts queued and
//! shown, and how far a finger has pulled the open sheet down.
//!
//! A sheet is open while the screen that draws it says so; only its pull
//! lives here, as a share of the sheet's travel with the clocked samples a
//! release reads the finger's velocity from. The toasts keep no clock of
//! their own: the poll hands them the window's and asks to be woken when
//! the next one is due.

use systemprompt_ui_components::motion::Flick;
use systemprompt_ui_components::theme::rune::Tx;
use systemprompt_ui_components::toast::{ToastQueue, ToastSpec};

/// The overlay layer's own state.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct OverlayState {
    pub toasts: ToastQueue,
    pull: Option<Flick>,
    clock: f64,
}

impl OverlayState {
    // Why: how far down the open sheet is held, as a share of its travel.
    #[must_use]
    pub fn pulled(&self) -> f32 {
        self.pull.and_then(|flick| flick.at()).unwrap_or(0.0)
    }

    #[must_use]
    pub const fn is_pulling(&self) -> bool {
        self.pull.is_some()
    }

    pub fn pull(&mut self, share: f32, clock: f64) {
        self.pull
            .get_or_insert_with(Flick::default)
            .sample(clock, share.clamp(0.0, 1.0));
    }

    // Why: lets the sheet go: true when the pull, carried on at its velocity
    // for `lookahead` seconds, passes halfway, and the caller dismisses it.
    pub fn release(&mut self, share: f32, clock: f64, lookahead: f32) -> bool {
        self.pull(share, clock);
        self.pull
            .take()
            .is_some_and(|flick| flick.completes(lookahead))
    }

    pub const fn cancel_pull(&mut self) {
        self.pull = None;
    }

    // Why: queues a toast at the clock the last poll read; its id dismisses it.
    pub fn toast(&mut self, spec: ToastSpec) -> u64 {
        self.toasts.push(spec, self.clock)
    }

    // Why: the poll's turn: toasts whose time is up leave, and the window is
    // woken when the next one's is. True when one left.
    pub(super) fn tick(&mut self, tx: &mut Tx) -> bool {
        self.clock = tx.clock();
        let left = !self.toasts.expire(self.clock).is_empty();
        if let Some(due) = self.toasts.next_deadline() {
            tx.wake_at(due);
        }
        left
    }
}
