//! A transient notification on rune-kit's toast, and the region toasts stack
//! in. Which toasts show and for how long is the caller's.

mod queue;

pub use queue::{Queued, ToastQueue, ToastSpec};

use crate::feedback::Tone;
use crate::theme::Tokens;
use crate::theme::rune::{El, Tx, el};
use crate::theme::rune_kit::{Kit, Toast as KitToast, ToastRegion as KitToastRegion};

type AttachKit<T> = Box<dyn FnOnce(T, &Kit) -> T>;

/// One notification: a tone mark, a title, an optional description, an
/// optional action and an optional close button.
pub struct Toast {
    key: String,
    tone: Tone,
    title: String,
    description: Option<String>,
    attach: Vec<AttachKit<KitToast>>,
}

impl Toast {
    pub fn new(key: impl Into<String>, tone: Tone, title: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            tone,
            title: title.into(),
            description: None,
            attach: Vec::new(),
        }
    }

    #[must_use]
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    #[must_use]
    pub fn action<S: 'static>(
        mut self,
        label: impl Into<String>,
        f: impl Fn(&mut S, &mut Tx) + 'static,
    ) -> Self {
        let label = label.into();
        self.attach.push(Box::new(move |toast: KitToast, k: &Kit| {
            toast.action(k, &label, true, f)
        }));
        self
    }

    #[must_use]
    pub fn on_close<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.attach
            .push(Box::new(move |toast: KitToast, _: &Kit| toast.on_close(f)));
        self
    }

    pub fn build(self, t: &Tokens) -> El {
        let k = &t.kit;
        let size = t.layout.space.sm;
        let mark = el()
            .size(size, size)
            .radius(t.layout.radius_full)
            .fill(self.tone.colors(t).solid);
        let mut toast = KitToast::new(self.key, self.title).lead(mark);
        if let Some(description) = self.description {
            toast = toast.description(description);
        }
        for attach in self.attach {
            toast = attach(toast, k);
        }
        let overlay = t.motion.overlay;
        toast
            .build(k)
            .role(self.tone.role())
            .token_motion(overlay)
            .transition_motion(overlay, overlay)
    }
}

/// The stack toasts live in, named for assistive technology by the caller.
pub struct ToastRegion {
    label: String,
    toasts: Vec<El>,
}

impl ToastRegion {
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            toasts: Vec::new(),
        }
    }

    #[must_use]
    pub fn toast(mut self, toast: El) -> Self {
        self.toasts.push(toast);
        self
    }

    pub fn build(self, t: &Tokens) -> El {
        let mut region = KitToastRegion::new();
        for toast in self.toasts {
            region = region.toast(toast);
        }
        region
            .build(&t.kit)
            .label(self.label)
            .gap(t.layout.space.md)
    }
}
