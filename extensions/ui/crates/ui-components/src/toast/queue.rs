//! A queue of toasts: each shows for its timeout once it is on screen, at
//! most `visible` at a time, newest last; an undo action hands the toast back
//! to the caller, and the region announces each arrival politely. The queue
//! keeps no clock: the caller passes the time to [`ToastQueue::expire`] and
//! wakes the view at [`ToastQueue::next_deadline`].

use std::rc::Rc;

use super::{Toast, ToastRegion};
use crate::feedback::Tone;
use crate::theme::Tokens;
use crate::theme::rune::{El, LiveRegion};

// Why: the theme has no toast timeout token (listed in the hand-off); six
// seconds leaves time to read a two-line toast and reach its undo.
const DEFAULT_TIMEOUT: f64 = 6.0;
const DEFAULT_VISIBLE: usize = 3;

/// What a queued toast says and does.
#[derive(Debug, Clone, PartialEq)]
pub struct ToastSpec {
    pub tone: Tone,
    pub title: String,
    pub description: Option<String>,
    pub undo: Option<String>,
    pub timeout: f64,
}

impl ToastSpec {
    pub fn new(tone: Tone, title: impl Into<String>) -> Self {
        Self {
            tone,
            title: title.into(),
            description: None,
            undo: None,
            timeout: DEFAULT_TIMEOUT,
        }
    }

    #[must_use]
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    // Why: Adds an undo action with this label.
    #[must_use]
    pub fn undo(mut self, label: impl Into<String>) -> Self {
        self.undo = Some(label.into());
        self
    }

    #[must_use]
    pub const fn timeout(mut self, seconds: f64) -> Self {
        self.timeout = seconds;
        self
    }
}

/// A toast in the queue: its id, what it says, and when it leaves once
/// shown.
#[derive(Debug, Clone, PartialEq)]
pub struct Queued {
    pub id: u64,
    pub spec: ToastSpec,
    deadline: Option<f64>,
}

/// The toasts waiting and showing, oldest first.
#[derive(Debug, Clone, PartialEq)]
pub struct ToastQueue {
    items: Vec<Queued>,
    next: u64,
    visible: usize,
}

impl Default for ToastQueue {
    fn default() -> Self {
        Self::new(DEFAULT_VISIBLE)
    }
}

impl ToastQueue {
    #[must_use]
    pub fn new(visible: usize) -> Self {
        Self {
            items: Vec::new(),
            next: 0,
            visible: visible.max(1),
        }
    }

    // Why: Queues a toast; it starts its timeout when it comes on screen at
    // `now` or at a later [`Self::expire`].
    pub fn push(&mut self, spec: ToastSpec, now: f64) -> u64 {
        let id = self.next;
        self.next += 1;
        self.items.push(Queued {
            id,
            spec,
            deadline: None,
        });
        self.arm(now);
        id
    }

    // Why: Takes a toast out (its close button, or the caller after an undo).
    pub fn dismiss(&mut self, id: u64) -> Option<Queued> {
        let at = self.items.iter().position(|q| q.id == id)?;
        Some(self.items.remove(at))
    }

    // Why: Drops every shown toast whose time is up at `now` and starts the
    // timeout of those that came on screen. Returns the ids it dropped.
    pub fn expire(&mut self, now: f64) -> Vec<u64> {
        let mut gone = Vec::new();
        loop {
            self.arm(now);
            let due = self
                .shown()
                .iter()
                .find(|q| q.deadline.is_some_and(|d| d <= now))
                .map(|q| q.id);
            match due {
                Some(id) => {
                    self.dismiss(id);
                    gone.push(id);
                },
                None => return gone,
            }
        }
    }

    // Why: When the next shown toast's time is up.
    #[must_use]
    pub fn next_deadline(&self) -> Option<f64> {
        self.shown()
            .iter()
            .filter_map(|q| q.deadline)
            .min_by(f64::total_cmp)
    }

    // Why: The toasts on screen, oldest first.
    #[must_use]
    pub fn shown(&self) -> &[Queued] {
        &self.items[..self.items.len().min(self.visible)]
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.items.len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    fn arm(&mut self, now: f64) {
        let visible = self.visible;
        for q in self.items.iter_mut().take(visible) {
            q.deadline.get_or_insert(now + q.spec.timeout);
        }
    }

    // Why: The region with the shown toasts. A close removes the toast through
    // `access`; an undo calls `on_undo` with its id, and the caller reverts
    // the change and dismisses it.
    pub fn view<S: 'static>(
        &self,
        t: &Tokens,
        label: impl Into<String>,
        access: fn(&mut S) -> &mut Self,
        on_undo: impl Fn(&mut S, u64) + 'static,
    ) -> El {
        let on_undo = Rc::new(on_undo);
        let mut region = ToastRegion::new(label);
        for (order, q) in self.shown().iter().enumerate() {
            let id = q.id;
            let mut toast = Toast::new(format!("toast-{id}"), q.spec.tone, q.spec.title.clone())
                .order(order)
                .on_close(move |s: &mut S| {
                    access(s).dismiss(id);
                });
            if let Some(description) = &q.spec.description {
                toast = toast.description(description.clone());
            }
            if let Some(undo) = &q.spec.undo {
                let undo_fn = on_undo.clone();
                toast = toast.action(undo.clone(), move |s: &mut S, _| undo_fn(s, id));
            }
            region = region.toast(toast.build(t));
        }
        region.build(t).live_region(LiveRegion::Polite)
    }
}

#[cfg(test)]
mod tests {
    use super::{ToastQueue, ToastSpec};
    use crate::feedback::Tone;

    fn spec(title: &str) -> ToastSpec {
        ToastSpec::new(Tone::Success, title).timeout(2.0)
    }

    #[test]
    fn a_shown_toast_leaves_at_its_timeout_and_the_next_starts_its_own() {
        let mut q = ToastQueue::new(1);
        let a = q.push(spec("a"), 0.0);
        let b = q.push(spec("b"), 0.5);
        assert_eq!(q.next_deadline(), Some(2.0));
        assert!(q.expire(1.9).is_empty());
        assert_eq!(q.expire(2.0), vec![a]);
        assert_eq!(q.shown()[0].id, b);
        assert_eq!(
            q.next_deadline(),
            Some(4.0),
            "b's clock starts when it shows"
        );
        assert_eq!(q.expire(4.0), vec![b]);
        assert!(q.is_empty());
    }

    #[test]
    fn dismissing_hands_the_toast_back_and_shows_the_next() {
        let mut q = ToastQueue::new(1);
        let a = q.push(spec("a").undo("Undo"), 0.0);
        q.push(spec("b"), 0.0);
        let back = q.dismiss(a).expect("a was queued");
        assert_eq!(back.spec.undo.as_deref(), Some("Undo"));
        assert_eq!(q.shown()[0].spec.title, "b");
        assert_eq!(q.dismiss(a), None);
    }
}
