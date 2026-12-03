//! A grid of cards drawn: as many columns as fit the width at the minimum
//! column width, each card as wide as its column, a line of words when
//! there is no card or while the cards load, and, when the caller can
//! reorder, a pointer drag that shows where the card will land and Alt with
//! an arrow moving the focused card (a line at a time up and down),
//! stopping at the first and last card. A measured grid takes its width
//! from its container.

use super::strings::GridWords;
use super::{columns, landing, neighbour};
use crate::drag_list::{DragItem, DragState};
use crate::locale::{Catalogue, Locale};
use crate::size_class::SizeClass;
use crate::theme::Tokens;
use crate::theme::rune::{Drag, El, Key, KeyEvent, Phase, col, el, row};
use crate::typography::caption;

// Why: a card is the item a reorderable list holds, so the grid takes the
// list's own item rather than a second record of the same shape.
pub type GridCard = DragItem;

type Measure<S> = fn(&mut S) -> &mut f32;

// Why: a laid-out width that moved less than half a point is the same
// width, so the grid does not run the view again for it.
const SETTLED: f32 = 0.5;

type Reorder<S> = (fn(&mut S) -> &mut DragState, fn(&mut S, usize, usize));

/// Cards laid out in as many columns as fit.
pub struct CardGrid<S> {
    key: String,
    label: String,
    width: f32,
    min: f32,
    locale: Locale,
    class: SizeClass,
    busy: bool,
    reduced: bool,
    cards: Vec<GridCard>,
    reorder: Option<Reorder<S>>,
    measure: Option<Measure<S>>,
}

impl<S: 'static> CardGrid<S> {
    // Why: `width` is the room the grid is given and `min` the narrowest
    // a column may get, both the caller's (a Drive card's least width).
    pub fn new(key: impl Into<String>, label: impl Into<String>, width: f32, min: f32) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            width,
            min,
            locale: Locale::En,
            class: SizeClass::Regular,
            busy: false,
            reduced: false,
            cards: Vec::new(),
            reorder: None,
            measure: None,
        }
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
    pub const fn busy(mut self, busy: bool) -> Self {
        self.busy = busy;
        self
    }

    // Why: pass `Cx::is_reduced_motion`: a moved card then lands at once.
    #[must_use]
    pub const fn reduced_motion(mut self, reduced: bool) -> Self {
        self.reduced = reduced;
        self
    }

    #[must_use]
    pub fn card(mut self, card: GridCard) -> Self {
        self.cards.push(card);
        self
    }

    // Why: the cards can be moved; the grid tells `moved` each move and
    // the caller changes its order.
    #[must_use]
    pub const fn reorder(
        mut self,
        access: fn(&mut S) -> &mut DragState,
        moved: fn(&mut S, usize, usize),
    ) -> Self {
        self.reorder = Some((access, moved));
        self
    }

    // Why: the grid fills its container and writes the width layout gave
    // it to `width`; the caller passes that back to `new`, so the column
    // count follows the room inside the page (a sidebar open or shut), not
    // the window.
    #[must_use]
    pub const fn measured(mut self, width: fn(&mut S) -> &mut f32) -> Self {
        self.measure = Some(width);
        self
    }

    // Why: the gap between cards: the space scale's medium step, a small
    // one at Compact.
    #[must_use]
    pub const fn gap(&self, t: &Tokens) -> f32 {
        if self.class.is_compact() {
            t.layout.space.sm
        } else {
            t.layout.space.md
        }
    }

    pub fn build(mut self, t: &Tokens, state: &DragState) -> El {
        let gap = self.gap(t);
        let grid = col()
            .key(self.key.clone())
            .role("list")
            .label(self.label.clone())
            .gap(gap)
            .busy(self.busy);
        let mut grid = match self.measure {
            Some(width) => grid.w_full().on_layout(move |s: &mut S, rect: [f32; 4]| {
                let held = width(s);
                if (*held - rect[2]).abs() > SETTLED {
                    *held = rect[2];
                }
            }),
            None => grid.w(self.width),
        };
        let quiet = if self.busy {
            Some(GridWords::Loading)
        } else if self.cards.is_empty() {
            Some(GridWords::Empty)
        } else {
            None
        };
        if let Some(word) = quiet {
            return grid.child(
                caption(t, self.class, word.text(self.locale)).key(format!("{}-quiet", self.key)),
            );
        }
        let (count, cell) = columns(self.width, self.min, gap);
        let cards = std::mem::take(&mut self.cards);
        let len = cards.len();
        let mut line = row().gap(gap);
        for (index, card) in cards.into_iter().enumerate() {
            if index > 0 && index % count == 0 {
                grid = grid.child(std::mem::replace(&mut line, row().gap(gap)));
            }
            let landing_here = state.held().is_some() && state.landing() == Some(index);
            if landing_here && state.held().is_some_and(|h| index < h) {
                line = line.child(indicator(t, &self.key));
            }
            line = line.child(self.cell(t, state, (index, count, cell, len), card));
            if landing_here && state.held().is_some_and(|h| index > h) {
                line = line.child(indicator(t, &self.key));
            }
        }
        grid.child(line)
    }

    fn cell(
        &self,
        t: &Tokens,
        state: &DragState,
        (index, count, width, len): (usize, usize, f32, usize),
        card: GridCard,
    ) -> El {
        let mut cell = col()
            .key(format!("{}-card-{}", self.key, card.id))
            .role("listitem")
            .label(card.label)
            .w(width)
            .radius(t.layout.control_radius)
            .child(card.body);
        let Some((access, moved)) = self.reorder else {
            return cell;
        };
        if state.held() == Some(index) {
            cell = cell.fill(t.colors.interaction_selected);
        }
        let gap = self.gap(t);
        let wide = count as isize;
        cell = cell
            .focusable(true)
            .on_drag(move |s: &mut S, d: &mut Drag, _| {
                let drag = access(s);
                match d.phase {
                    Phase::Down => drag.hold(index),
                    Phase::Up => {
                        if let Some((from, to)) = drag.release() {
                            moved(s, from, to);
                        }
                    },
                    Phase::Move => drag.hover(landing(
                        index,
                        (d.dx, d.dy),
                        (d.w + gap, d.h + gap),
                        count,
                        len,
                    )),
                }
            })
            .on_key(move |s: &mut S, ev: &KeyEvent, _| {
                if ev.key == Key::Escape && access(s).held().is_some() {
                    access(s).cancel();
                    return true;
                }
                let delta = match ev.key {
                    Key::Left => -1,
                    Key::Right => 1,
                    Key::Up => -wide,
                    Key::Down => wide,
                    _ => return false,
                };
                if !ev.mods.alt {
                    return false;
                }
                if let Some(to) = neighbour(index, delta, len) {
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
}

// Why: the upright line where a held card will land, in the focus colour
// and the focus ring's width.
fn indicator(t: &Tokens, key: &str) -> El {
    el().key(format!("{key}-drop"))
        .w(crate::focus::width(t))
        .h_full()
        .fill(crate::focus::color(t))
        .radius(t.layout.radius_full)
        .a11y_hidden()
}

impl<S> std::fmt::Debug for CardGrid<S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CardGrid")
            .field("key", &self.key)
            .field("label", &self.label)
            .field("cards", &self.cards)
            .finish_non_exhaustive()
    }
}
