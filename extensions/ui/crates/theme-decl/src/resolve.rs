//! Resolves a theme declaration: references followed, colours converted.
//!
//! Each scheme's roles resolve first, then its extras, gradients and named
//! shadows, which may refer to those roles. Ramp names are open, so a
//! missing ramp or step is reported where it is named. The fixed scales are
//! handed on as declared, font sizes at their upper bound, so a toolkit
//! reads the same values for the same step names whatever the web adds
//! beside them. Last, the css alias table is rendered once, so a name that
//! points at nothing fails here rather than in a generator.
//!
//! Copyright (c) systemprompt.io — Business Source License 1.1.
//! See <https://systemprompt.io> for licensing details.

use std::collections::BTreeMap;

use crate::color::{Oklch, Rgba};
use crate::css::css_table;
use crate::css_target::CssTarget;
use crate::decl::{PerScheme, THEME_SCHEMA_VERSION, ThemeDecl};
use crate::decl_motion::{MotionDecl, SceneSet, SpringSet, Stagger};
use crate::decl_scale::{
    Corners, ElevationScale, FontFamilies, FontSize, GlyphsDecl, LeadingScale, MetricsDecl,
    RadiusScale, ShapeSet, SpaceScale, TypeScale, WeightScale,
};
use crate::digest::digest;
use crate::error::{ResolveError, SchemeName};
use crate::names::{CssVar, RampName, ThemeId, TokenName};
use crate::resolve_motion::{scenes, shapes, stagger};
use crate::resolve_style::{check_scales, elevation, ramps, scheme_colors, springs};
use crate::roles::Scheme;
use crate::spring::SpringEasing;
use crate::waiver::Waiver;

/// A colour: OKLCH as declared or mixed, and its sRGB bytes after gamut fit.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedColor {
    pub oklch: Oklch,
    pub srgb: Rgba,
}

/// A shadow layer with its colour converted.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedShadow {
    pub x: f64,
    pub y: f64,
    pub blur: f64,
    pub spread: f64,
    pub color: Rgba,
    pub oklch: Oklch,
    pub inset: bool,
}

/// A linear gradient with its stops resolved.
#[derive(Debug, Clone, PartialEq)]
pub struct ResolvedGradient {
    pub angle: f64,
    pub stops: Vec<(ResolvedColor, Option<f64>)>,
}

/// Type with every size at the value a toolkit uses: `sizes` in px, fluid
/// sizes at their upper bound; `declared` keeps the sizes as written, for
/// CSS `clamp()`.
#[derive(Debug, Clone, PartialEq)]
pub struct ResolvedType {
    pub families: FontFamilies<Vec<String>>,
    pub sizes: TypeScale<f64>,
    pub declared: TypeScale<FontSize>,
    pub weights: WeightScale<u16>,
    pub leading: LeadingScale<f64>,
    pub extra_sizes: BTreeMap<TokenName, FontSize>,
    pub tracking: BTreeMap<TokenName, f64>,
}

/// A theme with every reference followed and every colour in sRGB.
///
/// `elevation` is the light scheme's, and the one a toolkit without schemes
/// reads; `elevation_dark` is the dark scheme's. `danger_fill` is set when
/// the declaration names one.
#[derive(Debug, Clone, PartialEq)]
pub struct ResolvedTheme {
    pub id: ThemeId,
    pub name: String,
    pub digest: String,
    pub light: Scheme<ResolvedColor>,
    pub dark: Scheme<ResolvedColor>,
    pub extras: PerScheme<BTreeMap<TokenName, ResolvedColor>>,
    pub gradients: PerScheme<BTreeMap<TokenName, ResolvedGradient>>,
    pub shadows: PerScheme<BTreeMap<TokenName, Vec<ResolvedShadow>>>,
    pub ramps: BTreeMap<RampName, BTreeMap<u16, ResolvedColor>>,
    pub ty: ResolvedType,
    pub space: SpaceScale<f64>,
    pub space_extra: BTreeMap<TokenName, f64>,
    pub radius: RadiusScale<Corners>,
    pub radius_extra: BTreeMap<TokenName, Corners>,
    pub corners: BTreeMap<TokenName, Corners>,
    pub shapes: Option<ShapeSet<Corners>>,
    pub layout: BTreeMap<TokenName, f64>,
    pub z: BTreeMap<TokenName, i32>,
    pub elevation: ElevationScale<Vec<ResolvedShadow>>,
    pub elevation_dark: ElevationScale<Vec<ResolvedShadow>>,
    pub motion: MotionDecl,
    pub springs: SpringSet<SpringEasing>,
    pub scenes: Option<SceneSet<SpringEasing>>,
    pub stagger: Option<Stagger>,
    pub glyphs: GlyphsDecl,
    pub metrics: MetricsDecl,
    pub danger_fill: Option<PerScheme<ResolvedColor>>,
    pub css: BTreeMap<CssVar, CssTarget>,
    pub waivers: Vec<Waiver>,
}

impl ResolvedTheme {
    #[must_use]
    pub const fn scheme(&self, name: SchemeName) -> &Scheme<ResolvedColor> {
        match name {
            SchemeName::Light => &self.light,
            SchemeName::Dark => &self.dark,
        }
    }

    #[must_use]
    pub const fn elevation_for(&self, name: SchemeName) -> &ElevationScale<Vec<ResolvedShadow>> {
        match name {
            SchemeName::Light => &self.elevation,
            SchemeName::Dark => &self.elevation_dark,
        }
    }
}

pub fn resolve(decl: &ThemeDecl) -> Result<ResolvedTheme, ResolveError> {
    if decl.schema != THEME_SCHEMA_VERSION {
        return Err(ResolveError::UnsupportedSchema {
            found: decl.schema,
            supported: THEME_SCHEMA_VERSION,
        });
    }
    let light = scheme_colors(decl, SchemeName::Light)?;
    let dark = scheme_colors(decl, SchemeName::Dark)?;
    check_scales(decl)?;
    let springs = springs(&decl.motion)?;
    let light_elevation = elevation(&decl.elevation)?;
    let dark_elevation = match &decl.elevation_dark {
        Some(scale) => elevation(scale)?,
        None => light_elevation.clone(),
    };
    let ty = &decl.ty;
    let theme = ResolvedTheme {
        id: decl.id.clone(),
        name: decl.name.clone(),
        digest: digest(decl),
        light: light.roles,
        dark: dark.roles,
        extras: PerScheme {
            light: light.extras,
            dark: dark.extras,
        },
        gradients: PerScheme {
            light: light.gradients,
            dark: dark.gradients,
        },
        shadows: PerScheme {
            light: light.shadows,
            dark: dark.shadows,
        },
        ramps: ramps(&decl.ramps)?,
        ty: ResolvedType {
            families: ty.families.clone(),
            sizes: ty
                .sizes
                .try_map(|_, size| Ok::<_, ResolveError>(size.max()))?,
            declared: ty.sizes.clone(),
            weights: ty.weights.clone(),
            leading: ty.leading.clone(),
            extra_sizes: ty.extra_sizes.clone(),
            tracking: ty.tracking.clone(),
        },
        space: decl.space.clone(),
        space_extra: decl.space_extra.clone(),
        radius: decl.radius.clone(),
        radius_extra: decl.radius_extra.clone(),
        corners: decl.corners.clone(),
        shapes: shapes(decl.shapes.as_ref(), &decl.corners)?,
        layout: decl.layout.clone(),
        z: decl.z.clone(),
        elevation: light_elevation,
        elevation_dark: dark_elevation,
        motion: decl.motion.clone(),
        springs,
        scenes: scenes(decl.motion.scenes.as_ref())?,
        stagger: stagger(decl.motion.stagger)?,
        glyphs: decl.glyphs.clone(),
        metrics: decl.metrics.clone(),
        danger_fill: light
            .danger_fill
            .zip(dark.danger_fill)
            .map(|(light, dark)| PerScheme { light, dark }),
        css: decl.css.clone(),
        waivers: decl.waivers.clone(),
    };
    css_table(&theme)?;
    Ok(theme)
}
