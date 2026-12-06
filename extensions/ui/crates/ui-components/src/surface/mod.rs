//! The one surface language: a neutral page, one raised fill with a hairline
//! edge and no shadow, and the floating and overlay layers popups sit on.
//!
//! Every surface takes its corners from the theme's shapes, which give one
//! small radius on every corner; the notched corner (three large corners, a
//! small top right) is the brand mark's, and a theme turns it back on for every
//! surface by pointing its `surface` corner set at a notched one. Cards,
//! toasts, the dialog and the palette use it. A popup's shadow is the toolkit's
//! analytic one, which follows each corner's radius. Every corner is continuous
//! (Fluent's, native bar N5).
//!
//! [`material`] is Fluent's material for what is not content: chrome alone
//! (the sidebar, the title bar) and the window ground show the live material;
//! every content layer ([`content`]) and card is opaque. Chrome sits
//! on the window's own material, and a transient surface (a flyout, a
//! dialog) is a tint over a blur of what lies behind it, opaque where the
//! environment asks for less (`crate::environment`).

mod path;
mod wordmark;

pub use path::{MARK_SIZES, brand_mark, notch_path};
pub use wordmark::{WORDMARK_GRID, wordmark};

use crate::theme::Tokens;
use crate::theme::rune::{Color, El, Shadow, SystemMaterial, col};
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
    const fn fill(self, k: &Kit) -> Color {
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

crate::opaque_debug!(Surface);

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
        .continuous_corners()
        .border(crate::layout::edge(t), k.c.border_base);
    k.elevate(edged, elevation.shadows(k))
}

// Why: The fill a surface at `elevation` takes, for a part drawn outside
// [`Surface`] that must match one.
#[must_use]
pub const fn fill(t: &Tokens, elevation: Elevation) -> Color {
    elevation.fill(&t.kit)
}

/// What kind of surface a [`material`] is:
///
/// `Chrome` (the tab strip, Home's left column) sits on the window's material;
/// `Flyout` (a menu, a popover, a tooltip, the palette) and `Dialog` (the model
/// picker, the permission request) are transient surfaces.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Material {
    Chrome,
    Flyout,
    Dialog,
}

// Why: the blur behind a transient surface is one level for every surface,
// so two flyouts never read as two materials, and with the tint it leaves
// nothing behind legible.
fn frosted(t: &Tokens, el: El, fill: Color) -> El {
    el.backdrop_blur(t.material.overlay_blur)
        .fill(t.kit.alpha(fill, t.material.overlay_tint))
}

// Why: Fluent's material by surface kind. Chrome over a live window material
// draws nothing of its own, so the material shows; without one it is the
// flat fill. A transient surface frosts what lies behind it (Rune's
// in-window blur over the Mica ground: the system's per-element Acrylic does
// not draw, R9), with the overlay radius, a hairline edge and the overlay
// shadow; under reduced transparency or on the CPU renderer it is the
// opaque overlay fill.
#[must_use]
pub fn material(t: &Tokens, el: El, kind: Material) -> El {
    let env = crate::environment::get();
    match kind {
        Material::Chrome => {
            if env.material {
                el.fill(t.material.ground)
            } else {
                el.fill(fill(t, Elevation::Flat))
            }
        },
        Material::Flyout | Material::Dialog => {
            let k = &t.kit;
            let base = fill(t, Elevation::Overlay);
            let skin = if env.translucent {
                frosted(t, el, base)
            } else {
                el.fill(base)
            };
            let edged = skin
                .radius(t.material.overlay_radius)
                .continuous_corners()
                .border(crate::layout::edge(t), k.c.border_base);
            k.elevate(edged, Elevation::Overlay.shadows(k))
        },
    }
}

// Why: a content layer (the conversation, a pane, the composer's dock) is
// the opaque app ground whether or not a material is live, so no wallpaper
// shows under text.
#[must_use]
pub fn content(t: &Tokens, el: El) -> El {
    el.fill(t.material.surface)
}

// Why: the frame root's ground: on macOS, where Rune hosts the material as
// a native view per element (`El::system_material`), the root asks for the
// sidebar vibrancy under its transparent fill; on Windows the system draws
// Mica Alt behind the whole window and the root only clears to it.
#[must_use]
pub fn window_ground(t: &Tokens, el: El) -> El {
    let el = el.fill(ground(t));
    if crate::environment::get().material && crate::environment::native_material() {
        el.system_material(if crate::environment::glass() {
            SystemMaterial::Glass
        } else {
            SystemMaterial::Sidebar
        })
    } else {
        el
    }
}

// Why: what the window clears to: transparent over a live material, the
// theme's ground otherwise (and under reduced transparency, when unfocused
// and on the CPU renderer, Windows' own fallback).
#[must_use]
pub fn ground(t: &Tokens) -> Color {
    if crate::environment::get().material {
        t.material.ground
    } else {
        t.kit.c.bg_base
    }
}
