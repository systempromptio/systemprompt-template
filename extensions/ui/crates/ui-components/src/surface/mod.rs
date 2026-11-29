//! The brand's notched surface: a box with three large corners and one small
//! one (top right), the corner the site draws on its cards. Cards, the
//! dialog and the brand mark use it. A surface sits on the theme's elevation
//! scale, and its shadow is the toolkit's analytic one, which follows each
//! corner's radius.

mod path;

pub use path::{brand_mark, notch_path};

use crate::theme::Tokens;
use crate::theme::rune::{Color, El, Shadow, col};
use crate::theme::rune_kit::Kit;

/// How far a surface stands off the page.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Elevation {
    Flat,
    #[default]
    Raised,
    Floating,
    Overlay,
}

impl Elevation {
    fn shadows(self, k: &Kit) -> &[Shadow] {
        match self {
            Self::Flat => &[],
            Self::Raised => &k.elevation.raised,
            Self::Floating => &k.elevation.floating,
            Self::Overlay => &k.elevation.overlay,
        }
    }

    // Why: floating and overlay surfaces take the fill rune-kit's own
    // popovers and dialogs use; the theme's float colour is the inverse
    // surface (a tooltip's), which would put dark text on dark.
    fn fill(self, k: &Kit) -> Color {
        match self {
            Self::Raised => k.c.surface_raised,
            Self::Flat | Self::Floating | Self::Overlay => k.c.layer_01,
        }
    }
}

/// The size of the notched corner set.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Notch {
    Small,
    #[default]
    Medium,
    Large,
}

/// The four radii of a notched box: top left, top right (the notch),
/// bottom right, bottom left.
// Why: the theme declares the notched sets (corners.sm, .md, .lg) but the
// token reader does not expose them yet, so each set is composed from the
// radius scale at the same proportion, a large corner about three times the
// notch (listed in the hand-off for the theme crate).
#[must_use]
pub const fn corners(k: &Kit, notch: Notch) -> [f32; 4] {
    let r = &k.radius;
    let (main, small) = match notch {
        Notch::Small => (r.sm, r.xs),
        Notch::Medium => (r.lg, r.sm),
        Notch::Large => (r.xl, r.sm),
    };
    [main, small, main, main]
}

/// A notched box on the elevation scale, holding any children.
pub struct Surface {
    key: String,
    elevation: Elevation,
    notch: Notch,
    label: Option<String>,
    children: Vec<El>,
}

impl Surface {
    pub fn new(key: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            elevation: Elevation::default(),
            notch: Notch::default(),
            label: None,
            children: Vec::new(),
        }
    }

    #[must_use]
    pub const fn elevation(mut self, elevation: Elevation) -> Self {
        self.elevation = elevation;
        self
    }

    #[must_use]
    pub const fn notch(mut self, notch: Notch) -> Self {
        self.notch = notch;
        self
    }

    // Why: a labelled surface is a named group to a reader; an unlabelled
    // one is decoration around its children.
    #[must_use]
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    #[must_use]
    pub fn child(mut self, child: El) -> Self {
        self.children.push(child);
        self
    }

    pub fn build(self, t: &Tokens) -> El {
        let k = &t.kit;
        let mut el = col()
            .key(self.key)
            .padding(t.layout.space.md)
            .gap(t.layout.space.sm)
            .fill(self.elevation.fill(k))
            .children(self.children);
        if let Some(label) = self.label {
            el = el.role("group").label(label);
        }
        shape(t, el, self.elevation, self.notch)
    }
}

// Why: Gives any element the notched corners and the elevation's shadow and
// clip, for a surface built elsewhere (rune-kit's card).
#[must_use]
pub fn shape(t: &Tokens, el: El, elevation: Elevation, notch: Notch) -> El {
    let k = &t.kit;
    let radii = corners(k, notch);
    k.elevate(el.corners(radii), elevation.shadows(k))
}
