//! A short hint for a trigger, on rune-kit's tooltip. While it shows, its
//! text describes the trigger in the tree; whether it shows is the caller's.

use crate::popover::Placement;
use crate::theme::Tokens;
use crate::theme::rune::{El, row};
use crate::theme::rune_kit::Tooltip as KitTooltip;

/// A tooltip: the trigger in place and the tip in the overlay layer.
#[expect(
    missing_debug_implementations,
    reason = "Rune elements and callbacks have no Debug"
)]
pub struct Tooltip {
    key: String,
    trigger: El,
    text: String,
    open: bool,
    placement: Placement,
}

impl Tooltip {
    pub fn new(key: impl Into<String>, trigger: El, text: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            trigger,
            text: text.into(),
            open: false,
            placement: Placement::Bottom,
        }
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

    // Why: rune-kit anchors the tip to a row around the trigger, and a
    // column stretches that row to its full width, which centres the tip on
    // the column; inside a row of its own the anchor hugs the trigger.
    pub fn build(self, t: &Tokens, layer: &mut Vec<El>) -> El {
        row().child(
            KitTooltip::new(self.key)
                .trigger(self.trigger)
                .label(self.text)
                .open(self.open)
                .placement(self.placement)
                .build(&t.kit, layer),
        )
    }
}
