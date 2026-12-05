//! The css alias table: every `--sp-*` name with its light and dark text.
//!
//! The table is ordered by custom property name. Values that do not depend
//! on the scheme carry the same text twice, so a generator writes either
//! one `:root` block or a light and a dark block by formatting alone.
//!
//! Copyright (c) systemprompt.io — Business Source License 1.1.
//! See <https://systemprompt.io> for licensing details.

use std::collections::BTreeMap;

use crate::css_target::{CssTarget, PaintName, StaggerPart};
use crate::css_text as text;
use crate::error::{Origin, ResolveError, SchemeName};
use crate::names::{CssVar, TokenName};
use crate::resolve::{ResolvedColor, ResolvedTheme};

/// One custom property and its value in each scheme.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CssRow {
    pub name: CssVar,
    pub light: String,
    pub dark: String,
}

pub fn css_table(theme: &ResolvedTheme) -> Result<Vec<CssRow>, ResolveError> {
    theme
        .css
        .iter()
        .map(|(name, target)| {
            Ok(CssRow {
                name: name.clone(),
                light: value(theme, SchemeName::Light, name, target)?,
                dark: value(theme, SchemeName::Dark, name, target)?,
            })
        })
        .collect()
}

fn find<'a, V>(
    name: &CssVar,
    kind: &'static str,
    map: &'a BTreeMap<TokenName, V>,
    key: &TokenName,
) -> Result<&'a V, ResolveError> {
    map.get(key).ok_or_else(|| ResolveError::UnknownName {
        at: Origin::Css(name.clone()),
        kind,
        name: key.clone(),
    })
}

fn declared<'a, V>(
    name: &CssVar,
    what: &'static str,
    value: Option<&'a V>,
) -> Result<&'a V, ResolveError> {
    value.ok_or_else(|| ResolveError::Undeclared {
        at: Origin::Css(name.clone()),
        what,
    })
}

fn ramp_color(
    theme: &ResolvedTheme,
    name: &CssVar,
    target: &crate::css_target::RampTarget,
) -> Result<ResolvedColor, ResolveError> {
    let at = Origin::Css(name.clone());
    let steps = theme
        .ramps
        .get(&target.ramp)
        .ok_or_else(|| ResolveError::UnknownRamp {
            at: at.clone(),
            ramp: target.ramp.clone(),
        })?;
    steps
        .get(&target.step)
        .copied()
        .ok_or_else(|| ResolveError::UnknownStep {
            at,
            ramp: target.ramp.clone(),
            step: target.step,
        })
}

fn value(
    theme: &ResolvedTheme,
    scheme: SchemeName,
    name: &CssVar,
    target: &CssTarget,
) -> Result<String, ResolveError> {
    let motion = &theme.motion;
    Ok(match target {
        CssTarget::Role(role) => text::color(*theme.scheme(scheme).get(*role)),
        CssTarget::Ramp(target) => text::color(ramp_color(theme, name, target)?),
        CssTarget::Extra(key) => text::color(*find(name, "extra", theme.extras.get(scheme), key)?),
        CssTarget::Gradient(key) => {
            text::gradient(find(name, "gradient", theme.gradients.get(scheme), key)?)
        },
        CssTarget::Channels(target) => {
            let paint = match &target.of {
                PaintName::Role { role } => *theme.scheme(scheme).get(*role),
                PaintName::Extra { extra } => {
                    *find(name, "extra", theme.extras.get(scheme), extra)?
                },
            };
            text::channels(paint.srgb, target.form)
        },
        CssTarget::Space(step) => text::px(*theme.space.get(*step)),
        CssTarget::SpaceExtra(key) => text::px(*find(name, "space step", &theme.space_extra, key)?),
        CssTarget::Radius(step) => text::corners(theme.radius.get(*step)),
        CssTarget::RadiusExtra(key) => {
            text::corners(find(name, "radius step", &theme.radius_extra, key)?)
        },
        CssTarget::Corners(key) => text::corners(find(name, "corner set", &theme.corners, key)?),
        CssTarget::Shadow(level) => text::shadows(theme.elevation_for(scheme).get(*level)),
        CssTarget::NamedShadow(key) => {
            text::shadows(find(name, "shadow", theme.shadows.get(scheme), key)?)
        },
        CssTarget::Spring(spring) => text::ms(f64::from(theme.springs.get(*spring).duration_ms)),
        CssTarget::SpringEasing(spring) => theme.springs.get(*spring).css(),
        CssTarget::Scene(scene) => text::ms(f64::from(
            declared(name, "scenes", theme.scenes.as_ref())?
                .get(*scene)
                .duration_ms,
        )),
        CssTarget::SceneEasing(scene) => declared(name, "scenes", theme.scenes.as_ref())?
            .get(*scene)
            .css(),
        CssTarget::Stagger(part) => {
            let stagger = declared(name, "stagger", theme.stagger.as_ref())?;
            text::ms(match part {
                StaggerPart::Step => stagger.step_ms,
                StaggerPart::Cap => stagger.cap_ms,
            })
        },
        CssTarget::DangerFill => {
            text::color(*declared(name, "danger fill", theme.danger_fill.as_ref())?.get(scheme))
        },
        CssTarget::Loop(name) => text::ms(motion.loops.get(*name).period * 1000.0),
        CssTarget::Duration(key) => text::ms(*find(name, "duration", &motion.durations, key)?),
        CssTarget::Easing(key) => text::easing(*find(name, "easing", &motion.easings, key)?),
        CssTarget::Transition(key) => {
            let transition = find(name, "transition", &motion.transitions, key)?;
            let duration = find(name, "duration", &motion.durations, &transition.duration)?;
            let easing = find(name, "easing", &motion.easings, &transition.easing)?;
            format!("{} {}", text::ms(*duration), text::easing(*easing))
        },
        CssTarget::Font(role) => text::families(theme.ty.families.get(*role)),
        CssTarget::Size(step) => text::font_size(theme.ty.declared.get(*step)),
        CssTarget::SizeExtra(key) => {
            text::font_size(find(name, "size", &theme.ty.extra_sizes, key)?)
        },
        CssTarget::Weight(step) => theme.ty.weights.get(*step).to_string(),
        CssTarget::Leading(step) => text::num(*theme.ty.leading.get(*step)),
        CssTarget::Tracking(key) => {
            text::em(*find(name, "tracking step", &theme.ty.tracking, key)?)
        },
        CssTarget::Glyph(step) => text::px(*theme.glyphs.sizes.get(*step)),
        CssTarget::Control(size) => text::px(*theme.metrics.control.get(*size)),
        CssTarget::Layout(key) => text::px(*find(name, "layout constant", &theme.layout, key)?),
        CssTarget::Z(key) => find(name, "stacking index", &theme.z, key)?.to_string(),
    })
}
