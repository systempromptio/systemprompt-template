//! The size class a view lays itself out for, read once from the width it is
//! given: Compact (a phone, a narrow window), Regular (a desktop window) and
//! Wide (a large display with room for a third column).

use std::sync::{Mutex, PoisonError};

use crate::theme::{Rows, Tokens};

// Why: one definition of the breakpoints: core's screen size classes, which
// the harness screens and these views both lay out by.
use systemprompt_ui_screens::size_class::{COMPACT_BELOW, WIDE_FROM};

static TOUCH: Mutex<Vec<(usize, &'static Tokens)>> = Mutex::new(Vec::new());

/// Compact rows and controls meet the touch minimum; Regular and Wide use
/// the dense desktop row. Every height comes from `Tokens::density`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum SizeClass {
    Compact,
    #[default]
    Regular,
    Wide,
}

impl SizeClass {
    #[must_use]
    pub fn from_width(width: f32) -> Self {
        if width < COMPACT_BELOW {
            Self::Compact
        } else if width < WIDE_FROM {
            Self::Regular
        } else {
            Self::Wide
        }
    }

    #[must_use]
    pub const fn is_compact(self) -> bool {
        matches!(self, Self::Compact)
    }

    #[must_use]
    pub const fn is_wide(self) -> bool {
        matches!(self, Self::Wide)
    }

    // Why: the heights this class lays out with: 28 to 32 points on a
    // desktop, the touch minimum on a phone.
    #[must_use]
    pub const fn rows(self, t: &Tokens) -> Rows {
        match self {
            Self::Regular | Self::Wide => t.density.desktop,
            Self::Compact => t.density.compact,
        }
    }

    #[must_use]
    pub const fn row_height(self, t: &Tokens) -> f32 {
        self.rows(t).row
    }

    // Why: The smallest side of anything pressable.
    #[must_use]
    pub const fn hit_target(self, t: &Tokens) -> f32 {
        self.rows(t).hit
    }

    // Why: the tokens a view of this class draws with, taken once at its
    // root: at Compact every control is a touch target (`Tokens::touch`),
    // built once per base tokens and kept, because a root's tokens live for
    // the process; Regular and Wide keep the theme's pointer metrics.
    #[must_use]
    pub fn tokens(self, t: &'static Tokens) -> &'static Tokens {
        if !self.is_compact() {
            return t;
        }
        let from = std::ptr::from_ref(t).addr();
        let mut kept = TOUCH.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some((_, touch)) = kept.iter().find(|(f, _)| *f == from) {
            return touch;
        }
        let touch: &'static Tokens = Box::leak(Box::new(t.touch()));
        kept.push((from, touch));
        touch
    }

    // Why: a toolbar, title bar or header row.
    #[must_use]
    pub const fn bar_height(self, t: &Tokens) -> f32 {
        self.rows(t).bar
    }
}

#[cfg(test)]
mod tests {
    use super::SizeClass;

    #[test]
    fn widths_map_to_the_three_classes_at_their_edges() {
        assert_eq!(SizeClass::from_width(390.0), SizeClass::Compact);
        assert_eq!(SizeClass::from_width(599.9), SizeClass::Compact);
        assert_eq!(SizeClass::from_width(600.0), SizeClass::Regular);
        assert_eq!(SizeClass::from_width(1199.9), SizeClass::Regular);
        assert_eq!(SizeClass::from_width(1200.0), SizeClass::Wide);
    }
}
