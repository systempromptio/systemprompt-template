//! What the kit has no slot for, as types of our own, and [`Tokens`], the
//! kit with all of them for one scheme.

use std::collections::BTreeMap;

use rune::{Color, Spring, TextStyle};
use rune_kit::Kit;

use crate::phone::PhoneColors;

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

/// The only motion the native bar allows (`05-native-feel.md` section 4) and
/// the springs the kit's controls settle on. `overlay_in` and `overlay_out`
/// are a popup's fade in and out, in seconds; `panel` a sidebar or details
/// panel's width; `disclosure` and `reflow` a row or folder opening. Views
/// name one of these; they never build a spring or a duration of their own
/// (gate G5).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Motion {
    pub control: Spring,
    pub hover: Spring,
    pub press: Spring,
    pub overlay: Spring,
    pub overlay_in: f32,
    pub overlay_out: f32,
    pub panel: Spring,
    pub disclosure: Spring,
    pub reflow: Spring,
    pub landing: Spring,
    pub pulse_period: f32,
    pub toast_timeout: f64,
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

/// Text styles beyond the kit's type scale: headings, long-form copy at the
/// relaxed leading, and the wordmark, the one text in the brand face.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Headings {
    pub title: TextStyle,
    pub heading: TextStyle,
    pub display: TextStyle,
    pub prose: TextStyle,
    pub wordmark: TextStyle,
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
/// `edge` a box's outline, half of it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Layout {
    pub space: Space,
    pub radius_none: f32,
    pub radius_full: f32,
    pub row: f32,
    pub row_tall: f32,
    pub min_hit_target: f32,
    pub sidebar_width: f32,
    pub control_radius: f32,
    pub hairline: f32,
    pub edge: f32,
}

/// The heights one size class lays out with, in points: a toolbar or title
/// bar, a one-line row, a two-line row, a control, and the least side of
/// anything pressable.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rows {
    pub bar: f32,
    pub row: f32,
    pub row_two_line: f32,
    pub control: f32,
    pub hit: f32,
}

/// The one metrics source for density: `desktop` is Regular and Wide, 28
/// to 32 points; `compact` is a phone, where the 44 point touch minimum
/// applies. Views and the proof read heights from here, never a literal.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Density {
    pub desktop: Rows,
    pub compact: Rows,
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
    pub density: Density,
    pub icons: Icons,
    pub corners: BTreeMap<String, [f32; 4]>,
    pub shapes: Shapes,
    pub phone: PhoneColors,
}
