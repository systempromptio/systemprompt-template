//! The non-colour scales of a declaration: type, space, radius and corners,
//! elevation and named shadows, gradients, glyphs and metrics.
//!
//! The fixed scales are closed sets, so every theme sets every step a toolkit
//! reads. Steps the web uses beyond them (extra space and radius steps,
//! extra type sizes, letter spacing, corner sets, named shadows) live in open
//! maps beside the fixed scale, keyed by the site's own step name. A font
//! size is a number of px or a fluid range; a toolkit reads its upper bound.
//!
//! Copyright (c) systemprompt.io — Business Source License 1.1.
//! See <https://systemprompt.io> for licensing details.

use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::decl::{ColorValue, Literal};
use crate::names::{TokenName, closed_set};

closed_set!(FontFamilies, FontRole { ui => Ui, mono => Mono, display => Display });
closed_set!(TypeScale, TypeStep {
    caption => Caption, small => Small, body => Body, body_large => BodyLarge,
    title => Title, heading => Heading, display => Display, mono => Mono,
});
closed_set!(WeightScale, WeightStep {
    normal => Normal, medium => Medium, semibold => Semibold, bold => Bold,
});
closed_set!(LeadingScale, LeadingStep {
    tight => Tight, snug => Snug, normal => Normal, relaxed => Relaxed,
});

/// Font stacks, sizes in px, weights, line heights, the sizes the web names
/// beyond the fixed scale, and letter spacing in em.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct TypeDecl {
    pub families: FontFamilies<Vec<String>>,
    pub sizes: TypeScale<FontSize>,
    pub weights: WeightScale<u16>,
    pub leading: LeadingScale<f64>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub extra_sizes: BTreeMap<TokenName, FontSize>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub tracking: BTreeMap<TokenName, f64>,
}

/// A font size: fixed px, or fluid between two px bounds. A toolkit uses
/// `max()`: the fixed value or the fluid upper bound.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(untagged)]
pub enum FontSize {
    Fixed(f64),
    Fluid(Box<FluidSize>),
}

impl FontSize {
    #[must_use]
    pub fn max(&self) -> f64 {
        match self {
            Self::Fixed(px) => *px,
            Self::Fluid(fluid) => fluid.max,
        }
    }
}

/// `clamp(min, rem rem + vw vw, max)` with `min` and `max` in px.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct FluidSize {
    pub min: f64,
    pub rem: f64,
    pub vw: f64,
    pub max: f64,
}

closed_set!(SpaceScale, SpaceStep {
    none => None, xxs => Xxs, xs => Xs, sm => Sm, md => Md, lg => Lg,
    xl => Xl, xxl => Xxl, xxxl => Xxxl,
});
closed_set!(RadiusScale, RadiusStep {
    none => None, xs => Xs, sm => Sm, md => Md, lg => Lg, xl => Xl, full => Full,
});

/// Corner radii in px, `[top-left, top-right, bottom-right, bottom-left]`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Corners(pub [f64; 4]);

closed_set!(ShapeSet, ShapeName {
    card => Card, dialog => Dialog, control => Control, brand_mark => BrandMark,
});

closed_set!(ElevationScale, ElevationLevel { xs => Xs, sm => Sm, md => Md, lg => Lg, xl => Xl });

/// One shadow of an elevation level, offsets and radii in px.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Shadow {
    pub x: f64,
    pub y: f64,
    pub blur: f64,
    pub spread: f64,
    pub color: Literal,
    #[serde(default)]
    pub inset: bool,
}

/// One layer of a named shadow; its colour is any colour expression.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ShadowLayer {
    pub x: f64,
    pub y: f64,
    pub blur: f64,
    #[serde(default)]
    pub spread: f64,
    pub color: ColorValue,
    #[serde(default)]
    pub inset: bool,
}

/// A linear gradient: an angle in degrees and at least two stops.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Gradient {
    pub angle: f64,
    pub stops: Vec<GradientStop>,
}

/// A gradient stop with an optional position in percent.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct GradientStop {
    pub color: ColorValue,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub at: Option<f64>,
}

closed_set!(GlyphScale, GlyphStep { sm => Sm, md => Md, lg => Lg });

/// The icon set by name, its sizes in px and stroke width.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct GlyphsDecl {
    pub set: String,
    pub sizes: GlyphScale<f64>,
    pub stroke: f64,
}

closed_set!(ControlScale, ControlSize { sm => Sm, md => Md, lg => Lg });

/// Control heights by size, row heights and the minimum hit target, in px.
///
/// The optional rest is what a toolkit and the web both read: the scale a
/// held press shrinks to, the scale and travel (px) an overlay enters from,
/// the backdrop blur and hairline width (px), a toast's time on screen (ms),
/// the sidebar's open width and the reading column's width (px), and the
/// size-class breakpoints: compact below `compact_below`, wide from
/// `wide_from` (px). Page layout constants and the stacking order live in
/// the declaration's `layout` and `z` maps.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct MetricsDecl {
    pub control: ControlScale<f64>,
    pub row: f64,
    pub row_tall: f64,
    pub min_hit_target: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub press_scale: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub overlay_scale: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub overlay_travel: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub backdrop_blur: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hairline: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub toast_timeout_ms: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sidebar_width: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reading_width: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub compact_below: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wide_from: Option<f64>,
}
