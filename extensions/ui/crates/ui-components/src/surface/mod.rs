//! The one surface language: a neutral page, one raised fill with a hairline
//! edge and no shadow, and the floating and overlay layers popups sit on.
//! Every surface takes its corners from the theme's shapes, which give one
//! small radius on every corner; the notched corner (three large corners, a
//! small top right) is the brand mark's, and a theme turns it back on for
//! every surface by pointing its `surface` corner set at a notched one.
//! Cards, toasts, the dialog and the palette use it. A popup's shadow is the
//! toolkit's analytic one, which follows each corner's radius.

mod path;
mod wordmark;

pub use path::{MARK_SIZES, brand_mark, notch_path};
pub use wordmark::{WORDMARK_GRID, wordmark};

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
    // Why: a raised surface on the page is set apart by its fill and its
    // hairline alone; only what floats over content casts a shadow.
    fn shadows(self, k: &Kit) -> &[Shadow] {
        match self {
            Self::Flat | Self::Raised => &[],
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

/// Which of the theme's shapes a box takes: a control's, a card's or a
/// dialog's.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Notch {
    Small,
    #[default]
    Medium,
    Large,
}

// Why: The four radii of a box: top left, top right, bottom right, bottom
// left, from the theme's shapes: small is a control's, medium a card's and
// large a dialog's. All three are the theme's one surface radius unless the
// theme turns the notch on.
#[must_use]
pub const fn corners(t: &Tokens, notch: Notch) -> [f32; 4] {
    let s = &t.shapes;
    match notch {
        Notch::Small => s.control,
        Notch::Medium => s.card,
        Notch::Large => s.dialog,
    }
}

/// A box on the elevation scale, holding any children.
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

// Why: Gives any element the theme's surface corners, the hairline edge and
// the elevation's shadow, for a surface built elsewhere (a
// dialog panel, a toast, the palette).
#[must_use]
pub fn shape(t: &Tokens, el: El, elevation: Elevation, notch: Notch) -> El {
    let k = &t.kit;
    let radii = corners(t, notch);
    let edged = el
        .corners(radii)
        .border(crate::layout::edge(t), k.c.border_base);
    k.elevate(edged, elevation.shadows(k))
}

// Why: The fill a surface at `elevation` takes, for a part drawn outside
// [`Surface`] that must match one.
#[must_use]
pub fn fill(t: &Tokens, elevation: Elevation) -> Color {
    elevation.fill(&t.kit)
}
