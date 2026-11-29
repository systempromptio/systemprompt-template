//! A transient notification on the notched surface, and the region toasts
//! stack in. Which toasts show and for how long is the caller's. Its status
//! dot is the tone's status mark, its action a secondary button, and the
//! newest toast enters a stagger step after the one before it.

mod queue;

pub use queue::{Queued, ToastQueue, ToastSpec};

use crate::button::{self, ButtonKind};
use crate::feedback::Tone;
use crate::surface::{self, Elevation, Notch};
use crate::theme::Tokens;
use crate::theme::rune::{Edge, El, Transition, Tx, col, el, row, text};
use crate::theme::rune_kit::{ControlSize, IconButton, IconButtonVariant};

type Attach<T> = Box<dyn FnOnce(T) -> T>;

// Why: a toast's width in body-text ems, room for a two-line message.
const MEASURE: f32 = 23.0;

/// One notification: a tone mark, a title, an optional description, an
/// optional action and an optional close button.
pub struct Toast {
    key: String,
    tone: Tone,
    title: String,
    description: Option<String>,
    actions: Vec<(String, Attach<El>)>,
    close: Option<Attach<El>>,
    order: usize,
}

impl Toast {
    pub fn new(key: impl Into<String>, tone: Tone, title: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            tone,
            title: title.into(),
            description: None,
            actions: Vec::new(),
            close: None,
            order: 0,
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
        let press: Attach<El> = Box::new(move |b: El| b.on_press_tx(f));
        self.actions.push((label.into(), press));
        self
    }

    #[must_use]
    pub fn on_close<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.close = Some(Box::new(move |b: El| b.on_press(f)));
        self
    }

    // Why: the toast's place in its stack, oldest first; each later toast
    // holds its entrance one stagger step longer.
    #[must_use]
    pub const fn order(mut self, order: usize) -> Self {
        self.order = order;
        self
    }

    pub fn build(self, t: &Tokens) -> El {
        let k = &t.kit;
        let s = &t.layout.space;
        let dot = el()
            .key("mark")
            .size(s.xs, s.xs)
            .radius(t.layout.radius_full)
            .fill(self.tone.colors(t).solid)
            .a11y_hidden();
        let mut copy = col()
            .key("content")
            .grow(1.0)
            .shrink()
            .gap(s.xxs)
            .a11y_hidden()
            .child(
                text(self.title.clone())
                    .key("title")
                    .font(k.ty.ui_medium)
                    .color(k.c.text_base)
                    .truncate(),
            );
        if let Some(d) = &self.description {
            copy = copy.child(
                text(d.clone())
                    .key("description")
                    .font(k.ty.ui)
                    .color(k.c.text_muted)
                    .wrap()
                    .w_full(),
            );
        }
        let lead = col().key("lead").h(k.ty.ui.line_height).center().child(dot);
        let mut top = row()
            .key("top")
            .w_full()
            .gap(s.sm)
            .items_start()
            .child(lead)
            .child(copy);
        if let Some(press) = self.close {
            let close = IconButton::new(k.glyph.close)
                .variant(IconButtonVariant::Ghost)
                .control_size(ControlSize::Small)
                .label(crate::theme::rune::labels::label(
                    crate::theme::rune::Label::Close,
                ))
                .build(k)
                .key("close");
            top = top.child(press(close));
        }
        let mut root = col()
            .key(self.key)
            .role(self.tone.role())
            .label(self.title)
            .description(self.description.unwrap_or_default())
            .w(k.ty.ui.size * MEASURE)
            .padding(s.md)
            .gap(s.sm)
            .fill(surface::fill(t, Elevation::Floating))
            .child(top);
        if !self.actions.is_empty() {
            let actions = self.actions.into_iter().map(|(label, press)| {
                let b = button::kit_button(t, ButtonKind::Secondary, label)
                    .control_size(ControlSize::Small)
                    .build(k);
                crate::motion::pressable(t, press(button::skin(t, ButtonKind::Secondary, b)))
            });
            root = root.child(
                row()
                    .key("actions")
                    .pl(s.xs + s.sm)
                    .gap(s.xs)
                    .children(actions),
            );
        }
        let overlay = t.motion.overlay;
        surface::shape(t, root, Elevation::Floating, Notch::Medium)
            .transition(Transition::move_edge(Edge::Bottom).combined(Transition::opacity()))
            .token_motion(overlay)
            .transition_motion(overlay, overlay)
            .enter_delay(stagger(t) * self.order as f32)
    }
}

// Why: The step between staggered entrances. The theme has no stagger token
// (listed in the hand-off); the press spring's duration is the shortest
// step it declares and sits inside U3's 30 ms an item.
#[must_use]
pub fn stagger(t: &Tokens) -> f32 {
    t.motion.press.duration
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
        let s = &t.layout.space;
        col()
            .key("toast-region")
            .role("region")
            .label(self.label)
            .pin(None, None, Some(s.xl), Some(s.xxl))
            .gap(s.sm)
            .children(self.toasts)
    }
}
