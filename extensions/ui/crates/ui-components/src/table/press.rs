//! A data table row that acts: the per-row press handler, and the focus,
//! hover and press looks a pressable row takes on top of its ground.

use std::fmt;
use std::rc::Rc;

use crate::theme::Tokens;
use crate::theme::rune::{El, Tx};

type Attach = dyn Fn(El, usize, String) -> El;

// Why: a closure has no equality, so two tables compare their handlers by
// identity; the table stays `Clone`, `PartialEq` and `Debug` for its callers.
#[derive(Clone)]
pub(super) struct RowPress(Rc<Attach>);

impl RowPress {
    pub(super) fn new<S: 'static>(f: impl Fn(&mut S, usize) + 'static) -> Self {
        let f = Rc::new(f);
        Self(Rc::new(move |line: El, r: usize, key: String| {
            let f = Rc::clone(&f);
            line.on_press_tx(move |s: &mut S, tx: &mut Tx| {
                f(s, r);
                tx.focus(key.clone(), false);
            })
        }))
    }
}

impl fmt::Debug for RowPress {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RowPress")
    }
}

impl PartialEq for RowPress {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

impl Eq for RowPress {}

// Why: a pressable row is one tab stop in the grid's roving group, Enter and
// Space press it, and the press moves keyboard focus to it; its ring sits on
// its edge as a list row's does, so it never covers the next row's hairline.
pub(super) fn pressable(t: &Tokens, line: El, press: &RowPress, r: usize, key: String) -> El {
    let ring = t
        .kit
        .interactive(line.focusable(true).press_on_return())
        .focus_ring(
            crate::focus::width(t),
            t.layout.space.none,
            crate::focus::color(t),
        );
    (press.0)(ring, r, key)
}
