//! A split layout: the main pane with an optional sidebar and inspector,
//!
//! the side panes on a raised layer and the main pane on the page, inset on the
//! space scale, and divided from the main pane by a hairline whose handle shows
//! on hover and keyboard focus.
//!
//! The divider is a separator with the pane's width as its value: a drag, the
//! arrow keys (Shift for a larger step) and a reader's increment resize the
//! pane; Home resets it. Each pane's width and openness live in a `PaneState`
//! the caller stores; opening and closing moves the width on the panel motion,
//! at once under reduced motion.

pub use crate::theme::rune_kit::PaneState;

mod grip;
mod strings;
pub use grip::{GripEnd, WidthGrip};
pub use strings::SplitWords;

use std::rc::Rc;

use crate::layout::hairline;
use crate::locale::{Catalogue, Locale};
use crate::pointer;
use crate::theme::Tokens;
use crate::theme::rune::{Drag, El, Key, KeyEvent, Phase, col, el, row};

type Access<S> = Rc<dyn for<'a> Fn(&'a mut S) -> &'a mut PaneState>;
type Pane = Box<dyn FnOnce(&Tokens, Locale) -> (El, El)>;

crate::opaque_debug!(SplitPane);

/// A main pane and the panes beside it.
pub struct SplitPane {
    key: String,
    main: El,
    sidebar: Option<Pane>,
    inspector: Option<Pane>,
    locale: Locale,
}

impl SplitPane {
    pub fn new(key: impl Into<String>, main: El) -> Self {
        Self {
            key: key.into(),
            main,
            sidebar: None,
            inspector: None,
            locale: Locale::default(),
        }
    }

    #[must_use]
    pub const fn locale(mut self, locale: Locale) -> Self {
        self.locale = locale;
        self
    }

    // Why: the pane reads its width and openness from the state the caller
    // keeps and writes a drag or a key back through `access`.
    #[must_use]
    pub fn sidebar<S: 'static>(
        mut self,
        state: &PaneState,
        access: impl for<'a> Fn(&'a mut S) -> &'a mut PaneState + 'static,
        content: El,
    ) -> Self {
        self.sidebar = Some(pane(*state, Rc::new(access), content, Side::Leading));
        self
    }

    #[must_use]
    pub fn inspector<S: 'static>(
        mut self,
        state: &PaneState,
        access: impl for<'a> Fn(&'a mut S) -> &'a mut PaneState + 'static,
        content: El,
    ) -> Self {
        self.inspector = Some(pane(*state, Rc::new(access), content, Side::Trailing));
        self
    }

    pub fn build(self, t: &Tokens) -> El {
        let k = &t.kit;
        let main = inset(t, col().key("main-pane").role("main"), self.main)
            .grow(1.0)
            .shrink()
            .min_w(t.layout.space.none)
            .fill(k.c.page);
        let mut split = row().key(self.key).w_full().h_full().fill(k.c.page);
        if let Some(sidebar) = self.sidebar {
            let (slot, divider) = sidebar(t, self.locale);
            split = split.child(slot).child(divider);
        }
        split = split.child(main);
        if let Some(inspector) = self.inspector {
            let (slot, divider) = inspector(t, self.locale);
            split = split.child(divider).child(slot);
        }
        split
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Side {
    Leading,
    Trailing,
}

impl Side {
    const fn sign(self) -> f32 {
        match self {
            Self::Leading => 1.0,
            Self::Trailing => -1.0,
        }
    }

    const fn name(self) -> &'static str {
        match self {
            Self::Leading => "sidebar",
            Self::Trailing => "inspector",
        }
    }

    const fn words(self) -> (SplitWords, SplitWords) {
        match self {
            Self::Leading => (SplitWords::Sidebar, SplitWords::ResizeSidebar),
            Self::Trailing => (SplitWords::Inspector, SplitWords::ResizeInspector),
        }
    }
}

// Why: a pane's content inset on the space scale, so titles never sit on
// the pane's edge.
fn inset(t: &Tokens, frame: El, content: El) -> El {
    let s = &t.layout.space;
    frame.h_full().px(s.md).py(s.sm).child(content)
}

fn pane<S: 'static>(state: PaneState, access: Access<S>, content: El, side: Side) -> Pane {
    Box::new(move |t: &Tokens, locale: Locale| {
        let key = side.name();
        let region = side.words().0.text(locale);
        let mut slot = inset(t, col().key(key).role("region").label(region), content)
            .w(state.shown_width())
            .clip_soft(t.layout.space.none)
            .fill(t.kit.c.layer_02)
            .token_motion(t.motion.panel);
        if !state.is_open() {
            slot = slot.a11y_hidden();
        }
        (slot, divider(t, &state, access, (side, locale)))
    })
}

// Why: The divider: a strip the width of the space scale's extra-small step
// that takes the pointer and the keyboard, with the hairline down its middle.
// Hover and keyboard focus fill the strip with the selection tint, so the
// handle shows where a drag or the arrows will act.
fn divider<S: 'static>(
    t: &Tokens,
    state: &PaneState,
    access: Access<S>,
    (side, locale): (Side, Locale),
) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    let key = side.name();
    let label = side.words().1.text(locale);
    let fine = s.xs;
    let coarse = s.xl;
    let (drag, keys, set) = (Rc::clone(&access), Rc::clone(&access), access);
    let line = el()
        .w(hairline(t))
        .h_full()
        .fill(k.c.border_base)
        .a11y_hidden();
    el().key(format!("{key}-divider"))
        .role("separator")
        .label(label)
        .range_value(
            f64::from(state.width()),
            f64::from(state.min_width()),
            f64::from(state.max_width()),
        )
        .range_step(f64::from(fine))
        .w(s.xs)
        .h_full()
        .center()
        .cursor(pointer::RESIZE_COLUMN)
        .focusable(true)
        .focus_fill(t.colors.selection)
        .focus_ring(hairline(t) * 2.0, -hairline(t), k.c.border_focus)
        .hover(t.colors.selection)
        .child(line)
        .on_drag(move |st: &mut S, d: &mut Drag, _| {
            let pane = drag(st);
            if d.phase == Phase::Down {
                d.data = pane.width();
            }
            pane.drag_to(d.dx.mul_add(side.sign(), d.data));
        })
        .on_key(move |st: &mut S, ev: &KeyEvent, _| {
            let pane = keys(st);
            let step = if ev.mods.shift { coarse } else { fine };
            match ev.key {
                Key::Left => pane.set_width(f32::mul_add(step, -side.sign(), pane.width())),
                Key::Right => pane.set_width(f32::mul_add(step, side.sign(), pane.width())),
                Key::Home => pane.reset_width(),
                _ => return false,
            }
            true
        })
        .on_set_value(move |st: &mut S, value, _| set(st).set_width(value as f32))
}
