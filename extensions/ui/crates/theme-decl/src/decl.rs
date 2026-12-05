//! The theme declaration as read from `themes/<brand>/theme.json`.
//!
//! Colours are authored in OKLCH. A role value is a literal, a step of a
//! ramp, another role, or a mix of two values; each may carry an alpha. A mix
//! `{"mix": [a, b], "ratio": r}` is `color-mix(in oklch, a r, b)`: `r` is
//! the share of the first operand. Every other group is a closed set of named
//! values, so a file that omits a key, adds an unknown one, or names a role
//! that does not exist is refused when it is read.
//!
//! Beside the roles a scheme may carry extra colours: an open map of named
//! values for page, chart and brand colours no role stands for. An extra may
//! refer to roles, ramps and other extras; a role may not refer to an extra,
//! so the role set a toolkit reads stays closed. An optional `danger_fill`
//! per scheme is the fill a destructive action paints under white text; it
//! is measured against white at 4.5:1 in both schemes. Every group added after
//! the first schema is optional and omitted from the canonical form when empty,
//! so older files keep their digest.
//!
//! Copyright (c) systemprompt.io — Business Source License 1.1.
//! See <https://systemprompt.io> for licensing details.

use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::color::Oklch;
use crate::css_target::CssTarget;
use crate::decl_motion::MotionDecl;
use crate::decl_scale::{
    Corners, ElevationScale, GlyphsDecl, Gradient, MetricsDecl, RadiusScale, Shadow, ShadowLayer,
    ShapeSet, SpaceScale, TypeDecl,
};
use crate::error::SchemeName;
use crate::names::{CssVar, RampName, ThemeId, TokenName};
use crate::roles::{Role, Scheme};
use crate::waiver::Waiver;

pub const THEME_SCHEMA_VERSION: u32 = 1;

/// One brand's theme: ramps, two schemes of roles, and every non-colour token.
///
/// Lengths are px. `elevation_dark`, when absent, is `elevation`. `shadows`
/// are named stacks whose layer colours resolve in each scheme; `space_extra`
/// and `radius_extra` are steps beyond the fixed scales, and `corners` the
/// corner sets beside the radius scale, such as the brand's notched card.
/// `shapes` names, for each surface that carries a corner set of its own
/// (cards, dialogs, controls, the brand mark), an entry of `corners`.
/// `layout` holds the page's layout constants (container width, header
/// height, sidebar widths, border widths) in px, and `z` its stacking order
/// as integers.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ThemeDecl {
    #[serde(rename = "$schema", default, skip_serializing_if = "Option::is_none")]
    pub schema_url: Option<String>,
    pub schema: u32,
    pub id: ThemeId,
    pub name: String,
    pub ramps: BTreeMap<RampName, Ramp>,
    pub schemes: Schemes,
    #[serde(rename = "type")]
    pub ty: TypeDecl,
    pub space: SpaceScale<f64>,
    pub radius: RadiusScale<Corners>,
    pub elevation: ElevationScale<Vec<Shadow>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub elevation_dark: Option<ElevationScale<Vec<Shadow>>>,
    #[serde(default, skip_serializing_if = "PerScheme::is_empty")]
    pub extras: PerScheme<BTreeMap<TokenName, ColorValue>>,
    #[serde(default, skip_serializing_if = "PerScheme::is_empty")]
    pub gradients: PerScheme<BTreeMap<TokenName, Gradient>>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub shadows: BTreeMap<TokenName, Vec<ShadowLayer>>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub space_extra: BTreeMap<TokenName, f64>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub radius_extra: BTreeMap<TokenName, Corners>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub corners: BTreeMap<TokenName, Corners>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shapes: Option<ShapeSet<TokenName>>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub layout: BTreeMap<TokenName, f64>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub z: BTreeMap<TokenName, i32>,
    pub motion: MotionDecl,
    pub glyphs: GlyphsDecl,
    pub metrics: MetricsDecl,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub danger_fill: Option<PerScheme<ColorValue>>,
    pub css: BTreeMap<CssVar, CssTarget>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub waivers: Vec<Waiver>,
}

/// One value per scheme for a group both schemes may extend.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PerScheme<V> {
    pub light: V,
    pub dark: V,
}

impl<V> PerScheme<V> {
    #[must_use]
    pub const fn get(&self, scheme: SchemeName) -> &V {
        match scheme {
            SchemeName::Light => &self.light,
            SchemeName::Dark => &self.dark,
        }
    }
}

impl<K, V> PerScheme<BTreeMap<K, V>> {
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.light.is_empty() && self.dark.is_empty()
    }
}

/// The light and dark role sets of a theme.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Schemes {
    pub light: Scheme<ColorValue>,
    pub dark: Scheme<ColorValue>,
}

/// A hue and chroma shared by a ramp's steps, each step a lightness that may
/// override the chroma or hue.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Ramp {
    pub hue: f64,
    pub chroma: f64,
    pub steps: BTreeMap<u16, RampStep>,
}

/// One step of a ramp.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RampStep {
    pub l: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub c: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub h: Option<f64>,
}

/// The value of one colour role.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(untagged)]
pub enum ColorValue {
    Literal(Literal),
    Ramp(RampRef),
    Role(RoleRef),
    Extra(ExtraRef),
    Mix(Mix),
    Keyword(ColorKeyword),
}

/// A colour named by a CSS keyword.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ColorKeyword {
    Transparent,
}

/// An extra colour of the same scheme; an alpha here replaces its own.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ExtraRef {
    pub extra: TokenName,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub alpha: Option<f64>,
}

/// An OKLCH colour written out, with an optional alpha.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Literal {
    pub oklch: Oklch,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub alpha: Option<f64>,
}

/// A step of a named ramp.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RampRef {
    pub ramp: RampName,
    pub step: u16,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub alpha: Option<f64>,
}

/// Another role of the same scheme; an alpha here replaces the role's own.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RoleRef {
    pub role: Role,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub alpha: Option<f64>,
}

/// `color-mix(in oklch, mix[0] ratio, mix[1])`; an alpha multiplies the
/// mixed alpha, which is 1 unless an operand is `transparent`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Mix {
    #[serde(rename = "mix")]
    pub operands: Box<[ColorValue; 2]>,
    pub ratio: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub alpha: Option<f64>,
}
