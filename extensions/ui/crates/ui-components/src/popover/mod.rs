//! A non-modal surface anchored to a trigger, on rune-kit's popover.
//!
//! It sizes to its content, flips and clamps to stay inside the window, and
//! fades in and out on the overlay motion. The trigger reads as expanded while
//! it is open; Escape, a click outside or the title row's close button asks
//! the caller to close it. The title row is the kit's pointer height, its
//! close button the small control.

pub use crate::theme::rune_kit::Placement;

use crate::motion;
use crate::theme::Tokens;
use crate::theme::rune::{El, row, text};
use crate::theme::rune_kit::{ControlSize, IconButton, IconButtonVariant, Popover as KitPopover};

type Attach<T> = Box<dyn FnOnce(T) -> T>;

crate::opaque_debug!(Popover);

/// A popover: a trigger in place and its content in the overlay layer.
pub struct Popover {
    key: String,
    trigger: El,
    title: Option<String>,
    label: Option<String>,
    body: Vec<El>,
    open: bool,
    placement: Placement,
    close: Option<Attach<KitPopover>>,
    press: Option<Attach<El>>,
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
            press: None,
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
        let press = f.clone();
        self.close = Some(Box::new(move |p: KitPopover| p.on_close(f)));
        self.press = Some(Box::new(move |b: El| b.on_press(press)));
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
        if let Some(label) = self.label {
            popover = popover.label(label);
        }
        if let Some(title) = self.title {
            popover = popover
                .label(title.clone())
                .child(title_row(t, title, self.press));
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

fn title_row(t: &Tokens, title: String, press: Option<Attach<El>>) -> El {
    let k = &t.kit;
    let mut header = row()
        .key("header")
        .w_full()
        .gap(t.layout.space.sm)
        .center_y()
        .justify_between()
        .child(
            text(title)
                .key("title")
                .font(k.ty.body_medium)
                .color(k.c.text_strong)
                .truncate(),
        );
    if let Some(press) = press {
        let close = IconButton::new(k.glyph.close)
            .variant(IconButtonVariant::Ghost)
            .control_size(ControlSize::Small)
            .label(crate::theme::rune::labels::label(
                crate::theme::rune::Label::Close,
            ))
            .build(k)
            .key("close");
        header = header.child(crate::focus::ring(t, press(close)));
    }
    header
}

// Why: rune-kit mounts its anchored surfaces at once and fades them out on
// its own curve; every surface it pushed from `from` on takes Fluent's
// flyout motion instead (8 pt rise and fade in, fade out), so a popover, a
// menu and a select open and close like every other flyout.
pub(crate) fn fade_from(t: &Tokens, layer: &mut Vec<El>, from: usize) {
    let pushed = layer.split_off(from);
    layer.extend(pushed.into_iter().map(|el| motion::flyout(t, el)));
}
