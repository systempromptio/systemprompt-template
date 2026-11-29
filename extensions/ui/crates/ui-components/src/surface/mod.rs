//! The brand's notched surface: a box with three large corners and one small
//! one (top right), the corner the site draws on its cards. Cards, toasts,
//! the dialog, the palette and the brand mark use it. A surface sits on the
//! theme's elevation scale, and its shadow is the toolkit's analytic one, which
//! follows each corner's radius.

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

// Why: The four radii of a notched box: top left, top right (the notch),
// bottom right, bottom left. The theme declares the notched sets
// (corners.sm, .md, .lg) but the token reader does not expose them yet, so
// each set is composed from the radius scale as the site's card draws it: a
// large corner on three sides and the radius scale's smallest step on the
// fourth (`border-radius: lg; border-top-right-radius: xs`). At a ratio of
// six or more to one the cut corner reads at a glance; the theme's own sets
// at three to one did not (listed in the hand-off for the theme crate).
#[must_use]
pub const fn corners(k: &Kit, notch: Notch) -> [f32; 4] {
    let r = &k.radius;
    let main = match notch {
        Notch::Small => r.md,
        Notch::Medium => r.lg,
        Notch::Large => r.xl,
    };
    [main, r.xs, main, main]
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

// Why: Gives any element the notched corners, the hairline edge the site's
// cards draw and the elevation's shadow, for a surface built elsewhere (a
// dialog panel, a toast, the palette).
#[must_use]
pub fn shape(t: &Tokens, el: El, elevation: Elevation, notch: Notch) -> El {
    let k = &t.kit;
    let radii = corners(k, notch);
    let edged = el
        .corners(radii)
        .border(crate::layout::hairline(t), k.c.border_base);
    k.elevate(edged, elevation.shadows(k))
}

// Why: The fill a surface at `elevation` takes, for a part drawn outside
// [`Surface`] that must match one.
#[must_use]
pub fn fill(t: &Tokens, elevation: Elevation) -> Color {
    elevation.fill(&t.kit)
}
