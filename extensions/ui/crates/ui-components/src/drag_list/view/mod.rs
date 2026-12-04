//! A reorderable list drawn: each item with its move menu, a pointer drag
//! that shows where the item will land, and Alt with an arrow along the
//! list's axis moving the focused item one place, stopping at the ends.
//! Vertical for a list, horizontal for a filmstrip. Under reduced motion
//! the items land at once.

use super::item::indicator;
use super::state::neighbour;
use super::strings::DragWords;
use super::{DragItem, DragState, landing};
use crate::icon_button::{IconButtonKind, IconButtonProps};
use crate::locale::{Catalogue, Locale};
use crate::menu::{Menu, MenuItem};
use crate::size_class::SizeClass;
use crate::theme::Tokens;
use crate::theme::rune::{Drag, El, Key, KeyEvent, Phase, col, row};
use crate::typography::caption;

mod move_menu;

/// Which way the items run.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Axis {
    #[default]
    Vertical,
    Horizontal,
}

/// A list the caller reorders: it is told each move and changes its items.
pub struct DragList<S> {
    key: String,
    label: String,
    axis: Axis,
    locale: Locale,
    class: SizeClass,
    disabled: bool,
    reduced: bool,
    items: Vec<DragItem>,
    access: fn(&mut S) -> &mut DragState,
    moved: fn(&mut S, usize, usize),
    pressed: Option<fn(&mut S, usize)>,
    move_menu: bool,
}

impl<S: 'static> DragList<S> {
    pub fn new(
        key: impl Into<String>,
        label: impl Into<String>,
        access: fn(&mut S) -> &mut DragState,
        moved: fn(&mut S, usize, usize),
    ) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            axis: Axis::Vertical,
            locale: Locale::En,
            class: SizeClass::Regular,
            disabled: false,
            reduced: false,
            items: Vec::new(),
            access,
            moved,
            pressed: None,
            move_menu: true,
        }
    }

    // Why: a press that did not travel opens the item; the cell holds the
    // drag, so the item's body cannot take the press itself.
    #[must_use]
    pub const fn pressed(mut self, pressed: fn(&mut S, usize)) -> Self {
        self.pressed = Some(pressed);
        self
    }

    #[must_use]
    pub const fn axis(mut self, axis: Axis) -> Self {
        self.axis = axis;
        self
    }

    #[must_use]
    pub const fn locale(mut self, locale: Locale) -> Self {
        self.locale = locale;
        self
    }

    #[must_use]
    pub const fn size_class(mut self, class: SizeClass) -> Self {
        self.class = class;
        self
    }

    #[must_use]
    pub const fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    // Why: pass `Cx::is_reduced_motion`: a moved item then lands at once.
    #[must_use]
    pub const fn reduced_motion(mut self, reduced: bool) -> Self {
        self.reduced = reduced;
        self
    }

    #[must_use]
    pub fn item(mut self, item: DragItem) -> Self {
        self.items.push(item);
        self
    }

    // Why: the menus mount in `layer`, the overlay the view places at its
    // root.
    pub fn build(mut self, t: &Tokens, state: &DragState, layer: &mut Vec<El>) -> El {
        let space = &t.layout.space;
        let base = match self.axis {
            Axis::Vertical => col().w_full(),
            Axis::Horizontal => row(),
        };
        let mut list = base
            .key(self.key.clone())
            .role("list")
            .label(self.label.clone())
            .gap(space.xs);
        if self.items.is_empty() {
            return list.child(
                caption(t, self.class, DragWords::Empty.text(self.locale))
                    .key(format!("{}-empty", self.key)),
            );
        }
        let items = std::mem::take(&mut self.items);
        let len = items.len();
        let (held, landing_at) = (state.held(), state.landing());
        for (index, item) in items.into_iter().enumerate() {
            let here = held.filter(|_| landing_at == Some(index));
            if here.is_some_and(|h| index < h) {
                list = list.child(indicator(t, &self.key, self.axis));
            }
            let place = Place { state, index, len };
            list = list.child(self.cell(t, place, item, layer));
            if here.is_some_and(|h| index > h) {
                list = list.child(indicator(t, &self.key, self.axis));
            }
        }
        list
    }

    fn cell(&self, t: &Tokens, place: Place<'_>, item: DragItem, layer: &mut Vec<El>) -> El {
        let Place { state, index, len } = place;
        let space = &t.layout.space;
        let key = format!("{}-item-{}", self.key, item.id);
        let mut cell = match self.axis {
            Axis::Vertical => row().w_full(),
            Axis::Horizontal => row(),
        }
        .key(key)
        .role("listitem")
        .label(item.label.clone())
        .gap(space.xs)
        .center_y()
        .radius(t.layout.control_radius)
        .child(item.body.grow(1.0));
        if self.disabled {
            return cell.disabled(true);
        }
        let menu = self
            .move_menu
            .then(|| self.menu(t, place, &item.label, layer));
        if state.held() == Some(index) {
            cell = cell.fill(t.colors.interaction_selected);
        }
        if let Some(pressed) = self.pressed {
            cell = cell.on_press(move |s: &mut S| pressed(s, index));
        }
        let (access, moved, axis) = (self.access, self.moved, self.axis);
        let gap = space.xs;
        cell = cell
            .children(menu)
            .description(DragWords::Hint.text(self.locale))
            .focusable(true)
            .on_drag(move |s: &mut S, d: &mut Drag, _| {
                let drag = access(s);
                let (travel, extent) = match axis {
                    Axis::Vertical => (d.dy, d.h),
                    Axis::Horizontal => (d.dx, d.w),
                };
                match d.phase {
                    Phase::Down => drag.hold(index),
                    Phase::Up => {
                        if let Some((from, to)) = drag.release() {
                            moved(s, from, to);
                        }
                    },
                    Phase::Move => drag.hover(landing(index, travel, extent + gap, len)),
                }
            })
            .on_key(move |s: &mut S, ev: &KeyEvent, _| {
                if ev.key == Key::Escape && access(s).held().is_some() {
                    access(s).cancel();
                    return true;
                }
                let forward = match (axis, &ev.key) {
                    (Axis::Vertical, Key::Up) | (Axis::Horizontal, Key::Left) => false,
                    (Axis::Vertical, Key::Down) | (Axis::Horizontal, Key::Right) => true,
                    _ => return false,
                };
                if !ev.mods.alt {
                    return false;
                }
                if let Some(to) = neighbour(index, forward, len) {
                    moved(s, index, to);
                }
                true
            });
        let cell = crate::focus::ring(t, t.kit.interactive(cell));
        if self.reduced {
            cell
        } else {
            crate::motion::moving(cell)
        }
    }

    fn menu(&self, t: &Tokens, place: Place<'_>, label: &str, layer: &mut Vec<El>) -> El {
        let Place { state, index, len } = place;
        let (access, moved) = (self.access, self.moved);
        let open = state.menu() == Some(index);
        let name = DragWords::MoveMenu.say(self.locale, &[("item", label)]);
        let trigger = IconButtonProps::new(
            format!("{}-move-{index}", self.key),
            &crate::glyphs::MORE,
            name.clone(),
        )
        .kind(IconButtonKind::Ghost)
        .expanded(open)
        .view(t, move |s: &mut S| {
            let drag = access(s);
            if drag.menu() == Some(index) {
                drag.close_menu();
            } else {
                drag.open_menu(index);
            }
        });
        // Why: a phone's finger needs the class's whole hit target.
        let trigger = if self.class.is_compact() {
            let hit = self.class.rows(t).hit;
            trigger.min_w(hit).min_h(hit)
        } else {
            trigger
        };
        let (back, on) = match self.axis {
            Axis::Vertical => (DragWords::MoveUp, DragWords::MoveDown),
            Axis::Horizontal => (DragWords::MoveLeft, DragWords::MoveRight),
        };
        let last = len - 1;
        let entries = [
            ("earlier", back, index.checked_sub(1)),
            ("later", on, neighbour(index, true, len)),
            ("first", DragWords::MoveFirst, (index > 0).then_some(0)),
            ("last", DragWords::MoveLast, (index < last).then_some(last)),
        ];
        let mut menu = Menu::new(format!("{}-menu-{index}", self.key), name, trigger)
            .open(open)
            .on_close(move |s: &mut S| access(s).close_menu());
        for (id, word, to) in entries {
            let item = MenuItem::new(format!("{}-{index}-{id}", self.key), word.text(self.locale))
                .disabled(to.is_none())
                .on_select(move |s: &mut S| {
                    access(s).close_menu();
                    if let Some(to) = to {
                        moved(s, index, to);
                    }
                });
            menu = menu.item(item);
        }
        menu.build(t, layer)
    }
}

// Why: where an item sits: the drag it may be part of, its index and the
// list's length.
#[derive(Clone, Copy)]
struct Place<'a> {
    state: &'a DragState,
    index: usize,
    len: usize,
}

impl<S> std::fmt::Debug for DragList<S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DragList")
            .field("key", &self.key)
            .field("label", &self.label)
            .field("items", &self.items)
            .finish_non_exhaustive()
    }
}
