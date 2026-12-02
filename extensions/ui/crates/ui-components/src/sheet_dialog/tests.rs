//! The ownership cases of `DynWork`'s guard.test.ts, escape.test.ts and
//! keys.test.ts.

use super::{Guard, Leave, Outcome, Presentation, presentation};
use crate::size_class::SizeClass;

#[test]
fn escape_closes_an_open_inner_popup_first() {
    let g = Guard {
        dirty: true,
        inner_open: true,
    };
    assert_eq!(g.leave(Leave::Escape), Outcome::CloseInner);
}

#[test]
fn the_backdrop_is_not_taken_by_an_inner_popup() {
    let g = Guard {
        dirty: false,
        inner_open: true,
    };
    assert_eq!(g.leave(Leave::Backdrop), Outcome::Close);
}

#[test]
fn a_dirty_dialog_asks_before_closing() {
    let g = Guard {
        dirty: true,
        inner_open: false,
    };
    for via in [Leave::Escape, Leave::Backdrop, Leave::CloseButton] {
        assert_eq!(g.leave(via), Outcome::Confirm);
    }
}

#[test]
fn compact_is_a_sheet() {
    assert_eq!(presentation(SizeClass::Compact), Presentation::Sheet);
    assert_eq!(presentation(SizeClass::Wide), Presentation::Centred);
}
