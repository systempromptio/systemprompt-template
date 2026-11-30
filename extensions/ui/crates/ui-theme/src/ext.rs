//! What the kit has no slot for, as types of our own, and [`Tokens`], the
//! kit with all of them for one scheme.

use std::collections::BTreeMap;

use rune::{Color, Spring, TextStyle};
use rune_kit::Kit;

/// The diff view's colours.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DiffColors {
    pub added_bg: Color,
    pub removed_bg: Color,
    pub added_fg: Color,
    pub removed_fg: Color,
    pub hunk_bg: Color,
}

/// Code highlighting colours, one per syntax role.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SyntaxColors {
    pub keyword: Color,
    pub string: Color,
    pub comment: Color,
    pub function: Color,
    pub type_name: Color,
    pub number: Color,
    pub constant: Color,
    pub operator: Color,
    pub punctuation: Color,
    pub variable: Color,
    pub property: Color,
    pub tag: Color,
    pub attribute: Color,
}

/// Colour roles that no kit field carries.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ExtraColors {
    pub text_disabled: Color,
    pub interaction_selected: Color,
    pub accent_subtle: Color,
    pub selection: Color,
    pub scrollbar_thumb: Color,
    pub scrollbar_thumb_hover: Color,
    pub scrollbar_track: Color,
    pub success_on_solid: Color,
    pub warning_on_solid: Color,
    pub danger_on_solid: Color,
    pub info_on_solid: Color,
}

/// Every named spring and loop (`03-motion.md`), the scene springs, the
/// list stagger and the motion constants that go with them. Views name one
/// of these; they never build a spring or a duration of their own (gate G5).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Motion {
    pub control: Spring,
    pub hover: Spring,
    pub press: Spring,
    pub overlay: Spring,
    pub disclosure: Spring,
    pub reflow: Spring,
    pub morph: Spring,
    pub pulse_period: f32,
    pub page_slide: Spring,
    pub dock_resolve: Spring,
    pub stagger: Stagger,
    pub press_scale: f32,
    pub overlay_scale: f32,
    pub overlay_travel: f32,
    pub toast_timeout: f64,
}

/// A list entrance stagger in seconds: each item starts `step` after the
/// one before, and none later than `cap` after the first.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Stagger {
    pub step: f32,
    pub cap: f32,
}

impl Stagger {
    #[must_use]
    pub fn delay(self, index: usize) -> f32 {
        let index = u16::try_from(index).unwrap_or(u16::MAX);
        (self.step * f32::from(index)).min(self.cap)
    }
}

/// The four radii (top left, top right, bottom right, bottom left) each
/// surface that has a corner set of its own draws with.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Shapes {
    pub card: [f32; 4],
    pub dialog: [f32; 4],
    pub control: [f32; 4],
    pub brand_mark: [f32; 4],
}

/// Text styles beyond the kit's type scale: headings in the display family,
/// and long-form copy at the relaxed leading.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Headings {
    pub title: TextStyle,
    pub heading: TextStyle,
    pub display: TextStyle,
    pub prose: TextStyle,
}

/// The space scale in points.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Space {
    pub none: f32,
    pub xxs: f32,
    pub xs: f32,
    pub sm: f32,
    pub md: f32,
    pub lg: f32,
    pub xl: f32,
    pub xxl: f32,
    pub xxxl: f32,
}

/// Layout tokens the kit has no field for. `hairline` is a rule's width and
/// `edge` a box's outline, half of it; `backdrop_blur` is the radius the
/// scrim under a modal overlay blurs the page by.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Layout {
    pub space: Space,
    pub radius_none: f32,
    pub radius_full: f32,
    pub row: f32,
    pub row_tall: f32,
    pub min_hit_target: f32,
    pub sidebar_width: f32,
    pub hairline: f32,
    pub edge: f32,
    pub backdrop_blur: f32,
}

/// The icon set by name, its sizes and stroke width in points.
#[derive(Debug, Clone, PartialEq)]
pub struct Icons {
    pub set: String,
    pub sm: f32,
    pub md: f32,
    pub lg: f32,
    pub stroke: f32,
}

/// One scheme of a theme: the kit every rune-kit component reads, and the
/// groups above.
#[derive(Debug, Clone)]
pub struct Tokens {
    pub kit: Kit,
    pub diff: DiffColors,
    pub syntax: SyntaxColors,
    pub colors: ExtraColors,
    pub motion: Motion,
    pub headings: Headings,
    pub layout: Layout,
    pub icons: Icons,
    pub corners: BTreeMap<String, [f32; 4]>,
    pub shapes: Shapes,
}
