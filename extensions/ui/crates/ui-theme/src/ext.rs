//! What the kit has no slot for, as types of our own, and [`Tokens`], the
//! kit with all of them for one scheme.

use std::collections::BTreeMap;

use rune::{Color, Curve, Easing, Spring, TextStyle};
use rune_kit::Kit;

use crate::chart::ChartColors;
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

/// The native bar's motion (`05-native-feel.md` section 4), Fluent's: the
/// WinUI durations `fast`, `normal`, `slow` and `emphasis` in seconds,
/// the `decelerate` (entering) and `accelerate` (leaving) curves, the
/// critically damped `layout` spring (a tab's width, a disclosure, a
/// panel), a first showing's stagger, and the rise and scale an overlay and a
/// new message travel. `overlay_in` and `overlay_out` are a flyout's in and
/// out; `panel`, `disclosure` and `reflow` the layout spring. Views name
/// one of these; they never build a spring or a duration of their own
/// (gate G5).
///
/// The phone's profile (section 7.1): `nav` a pushed page's slide, `drawer`
/// the drawer's travel, `sheet` a bottom sheet's, all without bounce and
/// following the finger while it drags; `keyboard` a docked bottom's lift in
/// seconds until the host reports the keyboard's own; `release_lookahead`
/// how far ahead, in seconds, a released drag is projected at its speed;
/// `drift` the covered page's share of the travel; `dim_falloff` the power
/// the scrim's progress is raised to.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Motion {
    pub fast: f32,
    pub normal: f32,
    pub slow: f32,
    pub emphasis: f32,
    pub decelerate: Easing,
    pub accelerate: Easing,
    pub layout: Spring,
    pub stagger_step: f32,
    pub stagger_max: usize,
    pub flyout_rise: f32,
    pub message_rise: f32,
    pub dialog_from: f32,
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
    pub nav: Spring,
    pub drawer: Spring,
    pub sheet: Spring,
    pub keyboard: f32,
    pub release_lookahead: f32,
    pub drift: f32,
    pub dim_falloff: f32,
}

impl Motion {
    /// The curve a docked bottom follows the keyboard on: the host's
    /// `duration` and UIKit `curve` when it reported them, else the
    /// `keyboard` default on the keyboard's own curve.
    #[must_use]
    pub fn keyboard_curve(&self, reported: Option<(f32, u32)>) -> Curve {
        let (duration, curve) = reported.unwrap_or((self.keyboard, KEYBOARD_OWN));
        let easing = match curve {
            0 => Easing::EASE_IN_OUT,
            1 => Easing::EASE_IN,
            2 => Easing::EASE_OUT,
            3 => Easing::LINEAR,
            _ => KEYBOARD_EASING,
        };
        Curve::tween(duration.max(0.0), easing)
    }

    /// The spring a docked bottom's layout follows the keyboard on: Rune's
    /// layout changes run on springs, so the keyboard's timed curve is met by
    /// a no-bounce spring of the same duration (the keyboard's own curve is
    /// itself a spring).
    #[must_use]
    pub fn keyboard_spring(&self, reported: Option<(f32, u32)>) -> Spring {
        let duration = reported.map_or(self.keyboard, |(duration, _)| duration);
        if duration > 0.0 {
            Spring::new(duration, 0.0)
        } else {
            Spring::NONE
        }
    }
}

// Why: UIKit reports the keyboard's own curve with a raw value outside the
// four named ones (7 on every iOS since 7); it is an unpublished spring and
// this Bezier is its usual approximation (hosts/ios keyboard.rs uses the same).
const KEYBOARD_OWN: u32 = 7;
const KEYBOARD_EASING: Easing = Easing::cubic(0.38, 0.7, 0.125, 1.0);

/// Fluent's materials for one scheme (native bar N5): `ground` is what the
/// window clears to over Mica Alt (transparent), `surface` the conversation
/// layer's translucent fill over it, `overlay_tint` how much of a
/// transient surface's fill stays over the blur behind it, `overlay_blur`
/// that blur's sigma in points, and `overlay_radius` a flyout's and a
/// dialog's corner.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Materials {
    pub ground: Color,
    pub surface: Color,
    pub overlay_tint: f32,
    pub overlay_blur: f32,
    pub overlay_radius: f32,
}

/// The signature moments for one scheme (native bar section 4.2): the
/// thinking shimmer's sheen colour, strength, period in seconds and band in
/// points; the ambient wash's three colours and its strength at a light's
/// centre; the arrival glow's colour, strength and reach in points; the
/// strength at its centre of the still glow behind the wordmark.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Effects {
    pub sheen: Color,
    pub sheen_strength: f32,
    pub sheen_period: f32,
    pub sheen_band: f32,
    pub wash: [Color; 3],
    pub wash_strength: f32,
    pub glow: Color,
    pub glow_strength: f32,
    pub glow_reach: f32,
    pub halo_strength: f32,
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
    pub surface_radius: f32,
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
    pub material: Materials,
    pub effects: Effects,
    pub diff: DiffColors,
    pub syntax: SyntaxColors,
    pub chart: ChartColors,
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
