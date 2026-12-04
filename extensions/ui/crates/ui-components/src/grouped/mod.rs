//! The phone's grouped lists: rows on a card on the grouped ground, the rule
//! between rows inset past the leading avatar or icon, a quiet section label
//! above a card, and a small dot for a row's state.
//!
//! A row is a phone row's height (the touch target and the space scale's step),
//! its title in the body step and its detail in the meta step, and a pointer
//! over a pressable row lifts it with the hover overlay while a press is a
//! tone change in one frame (native bar N2). A navigable row ends in a chevron.

mod card;
pub mod glyphs;
mod toggle;

pub use card::GroupedCard;
pub use toggle::toggle;

use crate::size_class::SizeClass;
use crate::theme::Tokens;
use crate::theme::rune::{Color, El, Transition, Tx, col, el, icon, row, text};

type Attach = Box<dyn FnOnce(El) -> El>;

#[must_use]
pub const fn row_height(t: &Tokens) -> f32 {
    SizeClass::Compact.hit_target(t) + t.layout.space.xs
}

#[must_use]
pub fn frame(t: &Tokens, key: impl Into<String>) -> El {
    let s = &t.layout.space;
    row()
        .key(key.into())
        .transition(Transition::none())
        .instant_changes()
        .w_full()
        .min_h(row_height(t))
        .px(s.md)
        .py(s.xxs)
        .gap(s.sm)
        .center_y()
}

// Why: Where a card's rule starts: past the row's inset, its leading element
// of `leading` points and the gap after it.
#[must_use]
pub fn inset(t: &Tokens, leading: Option<f32>) -> f32 {
    let s = &t.layout.space;
    leading.map_or(s.md, |side| s.md + side + s.sm)
}

#[must_use]
pub fn chevron(t: &Tokens) -> El {
    icon(&glyphs::CHEVRON_RIGHT, t.icons.md)
        .key("chevron")
        .color(t.phone.text_tertiary)
        .a11y_hidden()
}

#[must_use]
pub fn mark(
    t: &Tokens,
    key: impl Into<String>,
    label: impl Into<String>,
    color: Color,
    pulse: bool,
) -> El {
    let side = t.layout.space.xs;
    let dot = el()
        .key(key.into())
        .role("status")
        .label(label.into())
        .size(side, side)
        .radius(t.layout.radius_full)
        .fill(color)
        .busy(pulse);
    if pulse {
        dot.looping(crate::indicators::pulse(t))
    } else {
        dot
    }
}

#[must_use]
pub fn section_label(t: &Tokens, key: impl Into<String>, words: impl Into<String>) -> El {
    let words = words.into();
    text(words.clone())
        .key(key.into())
        .role("heading")
        .level(2)
        .label(words)
        .font(t.kit.ty.text_small_medium)
        .color(t.phone.text_tertiary)
        .px(t.layout.space.md)
}

crate::opaque_debug!(GroupedRow);

/// One row of a grouped list.
pub struct GroupedRow {
    key: String,
    title: String,
    subtitle: Option<String>,
    leading: Option<El>,
    meta: Option<String>,
    trailing: Vec<El>,
    chevron: bool,
    selected: bool,
    dense: bool,
    title_lines: usize,
    title_ink: Option<Color>,
    label: Option<String>,
    press: Option<Attach>,
    flight: Option<(String, String)>,
}

impl GroupedRow {
    pub fn new(key: impl Into<String>, title: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            title: title.into(),
            subtitle: None,
            leading: None,
            meta: None,
            trailing: Vec::new(),
            chevron: false,
            selected: false,
            dense: false,
            title_lines: 1,
            title_ink: None,
            label: None,
            press: None,
            flight: None,
        }
    }

    #[must_use]
    pub fn subtitle(mut self, subtitle: impl Into<String>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    #[must_use]
    pub fn leading(mut self, element: El) -> Self {
        self.leading = Some(element);
        self
    }

    #[must_use]
    pub fn meta(mut self, meta: impl Into<String>) -> Self {
        self.meta = Some(meta.into());
        self
    }

    #[must_use]
    pub fn trailing(mut self, element: El) -> Self {
        self.trailing.push(element);
        self
    }

    #[must_use]
    pub const fn chevron(mut self) -> Self {
        self.chevron = true;
        self
    }

    #[must_use]
    pub const fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    // Why: a statement that is the row's whole content wraps to this many
    // lines before it is cut, where a name is cut on its one line.
    #[must_use]
    pub const fn title_lines(mut self, lines: usize) -> Self {
        self.title_lines = lines;
        self
    }

    // Why: a tile of a two-column group: the touch target's height, the
    // tighter inset and the interface step, so two fit a drawer's width.
    #[must_use]
    pub const fn dense(mut self) -> Self {
        self.dense = true;
        self
    }

    #[must_use]
    pub const fn title_ink(mut self, ink: Color) -> Self {
        self.title_ink = Some(ink);
        self
    }

    #[must_use]
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    // Why: the row's title is one end of the connected flight to the header
    // of the page the row opens ([`crate::motion::connected`]); `id` is the
    // same on both ends.
    #[must_use]
    pub fn connected(mut self, place: impl Into<String>, id: impl Into<String>) -> Self {
        self.flight = Some((place.into(), id.into()));
        self
    }

    #[must_use]
    pub fn on_press<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.press = Some(Box::new(move |e: El| e.on_press(f)));
        self
    }

    #[must_use]
    pub fn on_press_tx<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.press = Some(Box::new(move |e: El| e.on_press_tx(f)));
        self
    }

    fn title_text(&self, t: &Tokens) -> El {
        let title = text(self.title.clone())
            .key("title")
            .font(if self.dense {
                t.kit.ty.ui
            } else {
                t.kit.ty.body
            })
            .color(self.title_ink.unwrap_or(t.phone.text));
        if self.title_lines > 1 {
            title.max_lines(self.title_lines)
        } else {
            title.truncate()
        }
    }

    pub fn build(self, t: &Tokens) -> El {
        let p = &t.phone;
        let s = &t.layout.space;
        let title = self.title_text(t);
        let mut copy = col()
            .key("copy")
            .grow(1.0)
            .shrink()
            .min_w(t.layout.space.none)
            .a11y_hidden()
            .child(match &self.flight {
                Some((place, id)) => crate::motion::connected(
                    t,
                    title.shrink().min_w(t.layout.space.none),
                    place,
                    id,
                ),
                None => title,
            });
        if let Some(subtitle) = self.subtitle {
            copy = copy.child(
                text(subtitle)
                    .key("subtitle")
                    .font(t.kit.ty.text_small)
                    .color(p.text_tertiary)
                    .truncate(),
            );
        }
        let mut root = frame(t, self.key).label(self.label.unwrap_or(self.title));
        if self.dense {
            root = root
                .min_h(SizeClass::Compact.hit_target(t))
                .px(s.sm)
                .gap(s.xs);
        }
        if self.selected {
            root = root
                .fill(p.selected_row)
                .radius(t.layout.control_radius)
                .focus_selected(true);
        }
        if let Some(leading) = self.leading {
            root = root.child(leading.a11y_hidden());
        }
        root = root.child(copy);
        if let Some(meta) = self.meta {
            root = root.child(
                text(meta)
                    .key("meta")
                    .font(t.kit.ty.text_small)
                    .color(p.text_tertiary)
                    .a11y_hidden(),
            );
        }
        root = root.children(self.trailing);
        if self.chevron {
            root = root.child(chevron(t));
        }
        let Some(press) = self.press else {
            return root.role("text");
        };
        let root = crate::motion::pressable(
            t,
            crate::focus::ring(
                t,
                root.role("button")
                    .focusable(true)
                    .hover(t.kit.c.hover)
                    .press_fill(p.pressed),
            ),
        );
        press(root)
    }
}
