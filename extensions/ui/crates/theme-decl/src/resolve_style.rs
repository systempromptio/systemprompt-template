//! The parts of resolution beyond the roles: a scheme's extras, gradients
//! and named shadows, elevation, ramps, spring easings, and the range and
//! name checks of the open scales and motion names.
//!
//! Copyright (c) systemprompt.io — Business Source License 1.1.
//! See <https://systemprompt.io> for licensing details.

use std::collections::{BTreeMap, BTreeSet};

use crate::decl::{Ramp, ThemeDecl};
use crate::decl_motion::{Easing, MotionDecl, SpringSet};
use crate::decl_scale::{
    Corners, ElevationScale, FontSize, RadiusStep, Shadow, SpaceStep, TypeStep,
};
use crate::error::{Field, Origin, ResolveError, SchemeName};
use crate::metrics::check_metrics;
use crate::names::{RampName, TokenName};
use crate::paint::{Painter, check, literal, ramp_step, resolve_roles};
use crate::resolve::{ResolvedColor, ResolvedGradient, ResolvedShadow};
use crate::resolve_motion::spring;
use crate::roles::Scheme;
use crate::spring::SpringEasing;

pub(crate) struct SchemeColors {
    pub(crate) roles: Scheme<ResolvedColor>,
    pub(crate) extras: BTreeMap<TokenName, ResolvedColor>,
    pub(crate) gradients: BTreeMap<TokenName, ResolvedGradient>,
    pub(crate) shadows: BTreeMap<TokenName, Vec<ResolvedShadow>>,
    pub(crate) danger_fill: Option<ResolvedColor>,
}

pub(crate) fn scheme_colors(
    decl: &ThemeDecl,
    scheme: SchemeName,
) -> Result<SchemeColors, ResolveError> {
    let roles = match scheme {
        SchemeName::Light => &decl.schemes.light,
        SchemeName::Dark => &decl.schemes.dark,
    };
    let extras = decl.extras.get(scheme);
    let mut painter = Painter::new(scheme, roles, extras, &decl.ramps);
    let roles = resolve_roles(&mut painter)?;
    let mut resolved_extras = BTreeMap::new();
    for name in extras.keys() {
        let at = Origin::Extra(scheme, name.clone());
        resolved_extras.insert(name.clone(), painter.extra(&at, name)?.finish());
    }
    let mut gradients = BTreeMap::new();
    for (name, gradient) in decl.gradients.get(scheme) {
        let at = Origin::Gradient(scheme, name.clone());
        check(&at, Field::Angle, gradient.angle, |_| true)?;
        let count = gradient.stops.len();
        check(&at, Field::Stops, count as f64, |n| n >= 2.0)?;
        let mut stops = Vec::with_capacity(count);
        for stop in &gradient.stops {
            if let Some(position) = stop.at {
                check(&at, Field::Position, position, |p| {
                    (0.0..=100.0).contains(&p)
                })?;
            }
            stops.push((painter.eval(&at, &stop.color)?.finish(), stop.at));
        }
        gradients.insert(
            name.clone(),
            ResolvedGradient {
                angle: gradient.angle,
                stops,
            },
        );
    }
    let mut shadows = BTreeMap::new();
    for (name, layers) in &decl.shadows {
        let at = Origin::Shadow(painter.scheme(), name.clone());
        let mut resolved = Vec::with_capacity(layers.len());
        for layer in layers {
            for value in [layer.x, layer.y, layer.blur, layer.spread] {
                check(&at, Field::Length, value, |_| true)?;
            }
            check(&at, Field::Length, layer.blur, |b| b >= 0.0)?;
            let color = painter.eval(&at, &layer.color)?.finish();
            resolved.push(ResolvedShadow {
                x: layer.x,
                y: layer.y,
                blur: layer.blur,
                spread: layer.spread,
                color: color.srgb,
                oklch: color.oklch,
                inset: layer.inset,
            });
        }
        shadows.insert(name.clone(), resolved);
    }
    let danger_fill = match &decl.danger_fill {
        Some(fill) => Some(
            painter
                .eval(&Origin::DangerFill(scheme), fill.get(scheme))?
                .finish(),
        ),
        None => None,
    };
    Ok(SchemeColors {
        roles,
        extras: resolved_extras,
        gradients,
        shadows,
        danger_fill,
    })
}

pub(crate) fn elevation(
    scale: &ElevationScale<Vec<Shadow>>,
) -> Result<ElevationScale<Vec<ResolvedShadow>>, ResolveError> {
    scale.try_map(|level, shadows| {
        shadows
            .iter()
            .map(|shadow| {
                let color = literal(&Origin::Elevation(level), shadow.color)?.finish();
                Ok(ResolvedShadow {
                    x: shadow.x,
                    y: shadow.y,
                    blur: shadow.blur,
                    spread: shadow.spread,
                    color: color.srgb,
                    oklch: color.oklch,
                    inset: shadow.inset,
                })
            })
            .collect()
    })
}

pub(crate) fn ramps(
    ramps: &BTreeMap<RampName, Ramp>,
) -> Result<BTreeMap<RampName, BTreeMap<u16, ResolvedColor>>, ResolveError> {
    let mut out = BTreeMap::new();
    for (name, ramp) in ramps {
        let mut steps = BTreeMap::new();
        for step in ramp.steps.keys() {
            let at = Origin::Scale("ramp", format!("{name}.{step}"));
            let oklch = ramp_step(ramps, &at, name, *step)?;
            steps.insert(
                *step,
                ResolvedColor {
                    oklch,
                    srgb: crate::color::Rgba::from_oklch(oklch, 1.0),
                },
            );
        }
        out.insert(name.clone(), steps);
    }
    Ok(out)
}

pub(crate) fn springs(motion: &MotionDecl) -> Result<SpringSet<SpringEasing>, ResolveError> {
    motion
        .springs
        .try_map(|name, decl| spring(Origin::Spring(name), decl))
}

fn same_keys<V, W>(
    group: &'static str,
    light: &BTreeMap<TokenName, V>,
    dark: &BTreeMap<TokenName, W>,
) -> Result<(), ResolveError> {
    let light: BTreeSet<_> = light.keys().collect();
    let dark: BTreeSet<_> = dark.keys().collect();
    light
        .symmetric_difference(&dark)
        .next()
        .map_or(Ok(()), |name| {
            Err(ResolveError::SchemeMismatch {
                group,
                name: (*name).clone(),
            })
        })
}

fn open_steps<V>(
    group: &'static str,
    steps: &BTreeMap<TokenName, V>,
    fixed: impl Fn(&str) -> bool,
    value: impl Fn(&Origin, &V) -> Result<(), ResolveError>,
) -> Result<(), ResolveError> {
    for (name, entry) in steps {
        if fixed(name.as_str()) {
            return Err(ResolveError::DuplicateStep {
                group,
                name: name.clone(),
            });
        }
        value(&Origin::Scale(group, name.to_string()), entry)?;
    }
    Ok(())
}

fn corners(at: &Origin, value: &Corners) -> Result<(), ResolveError> {
    value
        .0
        .iter()
        .try_for_each(|radius| check(at, Field::Length, *radius, |r| r >= 0.0))
}

fn font_size(at: &Origin, size: &FontSize) -> Result<(), ResolveError> {
    match size {
        FontSize::Fixed(px) => check(at, Field::Size, *px, |p| p > 0.0),
        FontSize::Fluid(fluid) => {
            check(at, Field::Size, fluid.min, |p| p > 0.0)?;
            check(at, Field::Size, fluid.max, |p| p >= fluid.min)?;
            check(at, Field::Size, fluid.rem, |_| true)?;
            check(at, Field::Size, fluid.vw, |_| true)
        },
    }
}

pub(crate) fn check_scales(decl: &ThemeDecl) -> Result<(), ResolveError> {
    same_keys("extra", &decl.extras.light, &decl.extras.dark)?;
    same_keys("gradient", &decl.gradients.light, &decl.gradients.dark)?;
    let none = |_: &str| false;
    open_steps(
        "space",
        &decl.space_extra,
        |n| SpaceStep::from_name(n).is_some(),
        |at, px| check(at, Field::Length, *px, |p| p >= 0.0),
    )?;
    open_steps(
        "radius",
        &decl.radius_extra,
        |n| RadiusStep::from_name(n).is_some(),
        corners,
    )?;
    open_steps("corners", &decl.corners, none, corners)?;
    decl.ty
        .sizes
        .try_map(|step, size| font_size(&Origin::Scale("size", step.to_string()), size))?;
    open_steps(
        "size",
        &decl.ty.extra_sizes,
        |n| TypeStep::from_name(n).is_some(),
        font_size,
    )?;
    open_steps("tracking", &decl.ty.tracking, none, |at, em| {
        check(at, Field::Length, *em, |_| true)
    })?;
    open_steps("layout", &decl.layout, none, |at, px| {
        check(at, Field::Length, *px, |p| p >= 0.0)
    })?;
    check_metrics(&decl.metrics)?;
    check_motion(&decl.motion)
}

fn check_motion(motion: &MotionDecl) -> Result<(), ResolveError> {
    for (name, ms) in &motion.durations {
        check(
            &Origin::Motion("duration", name.clone()),
            Field::Duration,
            *ms,
            |d| d > 0.0,
        )?;
    }
    for (name, easing) in &motion.easings {
        if let Easing::CubicBezier(curve) = easing {
            let at = Origin::Motion("easing", name.clone());
            let [x1, y1, x2, y2] = curve.cubic_bezier;
            for x in [x1, x2] {
                check(&at, Field::ControlPoint, x, |x| (0.0..=1.0).contains(&x))?;
            }
            for y in [y1, y2] {
                check(&at, Field::ControlPoint, y, |_| true)?;
            }
        }
    }
    for (name, transition) in &motion.transitions {
        let at = Origin::Motion("transition", name.clone());
        let missing = |kind, wanted: &TokenName| ResolveError::UnknownName {
            at: at.clone(),
            kind,
            name: wanted.clone(),
        };
        if !motion.durations.contains_key(&transition.duration) {
            return Err(missing("duration", &transition.duration));
        }
        if !motion.easings.contains_key(&transition.easing) {
            return Err(missing("easing", &transition.easing));
        }
    }
    Ok(())
}
