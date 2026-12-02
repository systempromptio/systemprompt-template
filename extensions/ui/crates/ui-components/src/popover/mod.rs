//! A non-modal surface anchored to a trigger, on rune-kit's popover.
//!
//! It sizes to its content, flips and clamps to stay inside the window, and
//! fades in and out on the overlay motion. The trigger reads as expanded while
//! it is open; Escape or a click outside asks the caller to close it.

pub use crate::theme::rune_kit::Placement;

use crate::motion;
use crate::theme::Tokens;
use crate::theme::rune::El;
use crate::theme::rune_kit::Popover as KitPopover;

type Attach<T> = Box<dyn FnOnce(T) -> T>;

/// A popover: a trigger in place and its content in the overlay layer.
#[expect(
    missing_debug_implementations,
    reason = "Rune elements and callbacks have no Debug"
)]
pub struct Popover {
    key: String,
    trigger: El,
    title: Option<String>,
    label: Option<String>,
    body: Vec<El>,
    open: bool,
    placement: Placement,
    close: Option<Attach<KitPopover>>,
}

impl Popover {
    pub fn new(key: impl Into<String>, trigger: El) -> Self {
        Self {
            key: key.into(),
            trigger,
            title: None,
            label: None,
            body: Vec::new(),
            open: false,
            placement: Placement::Bottom,
            close: None,
        }
    }

    #[must_use]
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    #[must_use]
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    #[must_use]
    pub fn child(mut self, child: El) -> Self {
        self.body.push(child);
        self
    }

    #[must_use]
    pub const fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    #[must_use]
    pub const fn placement(mut self, placement: Placement) -> Self {
        self.placement = placement;
        self
    }

    #[must_use]
    pub fn on_close<S: 'static>(mut self, f: impl Fn(&mut S) + Clone + 'static) -> Self {
        self.close = Some(Box::new(move |p: KitPopover| p.on_close(f)));
        self
    }

    pub fn build(self, t: &Tokens, layer: &mut Vec<El>) -> El {
        let s = &t.layout.space;
        let mut popover = KitPopover::new(self.key)
            .trigger(self.trigger)
            .open(self.open)
            .placement(self.placement)
            .padding(s.md)
            .gutter(s.xs);
        if let Some(title) = self.title {
            popover = popover.title(title);
        }
        if let Some(label) = self.label {
            popover = popover.label(label);
        }
        for child in self.body {
            popover = popover.child(child);
        }
        if let Some(close) = self.close {
            popover = close(popover);
        }
        let from = layer.len();
        let trigger = popover.build(&t.kit, layer);
        fade_from(t, layer, from);
        trigger
    }
}

// Why: rune-kit mounts its anchored surfaces at once and fades them out on
// its own curve; every surface it pushed from `from` on takes Fluent's
// flyout motion instead (8 pt rise and fade in, fade out), so a popover, a
// menu and a select open and close like every other flyout.
pub(crate) fn fade_from(t: &Tokens, layer: &mut Vec<El>, from: usize) {
    let pushed = layer.split_off(from);
    layer.extend(pushed.into_iter().map(|el| motion::flyout(t, el)));
}
