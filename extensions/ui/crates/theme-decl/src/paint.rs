//! Evaluates colour expressions in one scheme: literals, ramp steps, role
//! and extra references, mixes and `transparent`.
//!
//! A reference that reaches a role or extra already on its path is a cycle
//! and is reported with the whole path. A role may not refer to an extra.
//! A mix of two colours needs both opaque; a mix with `transparent` keeps
//! the other operand's colour and scales its alpha by that operand's share,
//! which is what `color-mix` in OKLCH computes. Every number is range
//! checked before it is used.
//!
//! Copyright (c) systemprompt.io — Business Source License 1.1.
//! See <https://systemprompt.io> for licensing details.

use std::collections::BTreeMap;

use crate::color::{Oklch, Rgba};
use crate::decl::{ColorValue, Literal, Mix, Ramp};
use crate::error::{Field, Origin, ResolveError, SchemeName};
use crate::names::{RampName, TokenName};
use crate::resolve::ResolvedColor;
use crate::roles::{Role, Scheme};

#[derive(Debug, Clone, Copy)]
pub(crate) struct Paint {
    oklch: Oklch,
    alpha: f64,
    clear: bool,
}

impl Paint {
    pub(crate) fn finish(self) -> ResolvedColor {
        ResolvedColor {
            oklch: self.oklch,
            srgb: Rgba::from_oklch(self.oklch, self.alpha),
        }
    }
}

pub(crate) fn check(
    at: &Origin,
    field: Field,
    value: f64,
    ok: impl Fn(f64) -> bool,
) -> Result<(), ResolveError> {
    if value.is_finite() && ok(value) {
        Ok(())
    } else {
        Err(ResolveError::OutOfRange {
            at: at.clone(),
            field,
            value,
        })
    }
}

fn alpha(at: &Origin, value: Option<f64>) -> Result<f64, ResolveError> {
    let value = value.unwrap_or(1.0);
    check(at, Field::Alpha, value, |a| (0.0..=1.0).contains(&a))?;
    Ok(value)
}

fn color(at: &Origin, oklch: Oklch) -> Result<Oklch, ResolveError> {
    check(at, Field::Lightness, oklch.0, |l| (0.0..=1.0).contains(&l))?;
    check(at, Field::Chroma, oklch.1, |c| c >= 0.0)?;
    check(at, Field::Hue, oklch.2, |_| true)?;
    Ok(oklch)
}

pub(crate) fn literal(at: &Origin, value: Literal) -> Result<Paint, ResolveError> {
    Ok(Paint {
        oklch: color(at, value.oklch)?,
        alpha: alpha(at, value.alpha)?,
        clear: false,
    })
}

pub(crate) fn ramp_step(
    ramps: &BTreeMap<RampName, Ramp>,
    at: &Origin,
    name: &RampName,
    step: u16,
) -> Result<Oklch, ResolveError> {
    let ramp = ramps.get(name).ok_or_else(|| ResolveError::UnknownRamp {
        at: at.clone(),
        ramp: name.clone(),
    })?;
    let entry = ramp
        .steps
        .get(&step)
        .ok_or_else(|| ResolveError::UnknownStep {
            at: at.clone(),
            ramp: name.clone(),
            step,
        })?;
    color(
        at,
        Oklch(
            entry.l,
            entry.c.unwrap_or(ramp.chroma),
            entry.h.unwrap_or(ramp.hue),
        ),
    )
}

pub(crate) struct Painter<'a> {
    scheme: SchemeName,
    roles: &'a Scheme<ColorValue>,
    extras: &'a BTreeMap<TokenName, ColorValue>,
    ramps: &'a BTreeMap<RampName, Ramp>,
    done: BTreeMap<Role, Paint>,
    path: Vec<Role>,
    extras_done: BTreeMap<TokenName, Paint>,
    extras_path: Vec<TokenName>,
}

impl<'a> Painter<'a> {
    pub(crate) const fn new(
        scheme: SchemeName,
        roles: &'a Scheme<ColorValue>,
        extras: &'a BTreeMap<TokenName, ColorValue>,
        ramps: &'a BTreeMap<RampName, Ramp>,
    ) -> Self {
        Self {
            scheme,
            roles,
            extras,
            ramps,
            done: BTreeMap::new(),
            path: Vec::new(),
            extras_done: BTreeMap::new(),
            extras_path: Vec::new(),
        }
    }

    pub(crate) const fn scheme(&self) -> SchemeName {
        self.scheme
    }

    pub(crate) fn role(&mut self, role: Role) -> Result<Paint, ResolveError> {
        if let Some(paint) = self.done.get(&role) {
            return Ok(*paint);
        }
        if let Some(start) = self.path.iter().position(|seen| *seen == role) {
            let mut path = self.path[start..].to_vec();
            path.push(role);
            return Err(ResolveError::Cycle {
                scheme: self.scheme,
                path,
            });
        }
        self.path.push(role);
        let paint = self.eval(&Origin::Role(self.scheme, role), self.roles.get(role));
        self.path.pop();
        let paint = paint?;
        self.done.insert(role, paint);
        Ok(paint)
    }

    pub(crate) fn extra(&mut self, at: &Origin, name: &TokenName) -> Result<Paint, ResolveError> {
        if let Some(paint) = self.extras_done.get(name) {
            return Ok(*paint);
        }
        if let Some(start) = self.extras_path.iter().position(|seen| seen == name) {
            let mut path = self.extras_path[start..].to_vec();
            path.push(name.clone());
            return Err(ResolveError::ExtraCycle {
                scheme: self.scheme,
                path,
            });
        }
        let extras = self.extras;
        let value = extras.get(name).ok_or_else(|| ResolveError::UnknownExtra {
            at: at.clone(),
            extra: name.clone(),
        })?;
        self.extras_path.push(name.clone());
        let paint = self.eval(&Origin::Extra(self.scheme, name.clone()), value);
        self.extras_path.pop();
        let paint = paint?;
        self.extras_done.insert(name.clone(), paint);
        Ok(paint)
    }

    pub(crate) fn eval(&mut self, at: &Origin, value: &ColorValue) -> Result<Paint, ResolveError> {
        match value {
            ColorValue::Literal(value) => literal(at, *value),
            ColorValue::Ramp(value) => Ok(Paint {
                oklch: ramp_step(self.ramps, at, &value.ramp, value.step)?,
                alpha: alpha(at, value.alpha)?,
                clear: false,
            }),
            ColorValue::Role(value) => {
                let target = self.role(value.role)?;
                with_alpha(at, target, value.alpha)
            },
            ColorValue::Extra(value) => {
                if matches!(at, Origin::Role(..)) {
                    return Err(ResolveError::ExtraInRole {
                        at: at.clone(),
                        extra: value.extra.clone(),
                    });
                }
                let target = self.extra(at, &value.extra)?;
                with_alpha(at, target, value.alpha)
            },
            ColorValue::Mix(value) => self.mix(at, value),
            ColorValue::Keyword(_) => Ok(Paint {
                oklch: Oklch(0.0, 0.0, 0.0),
                alpha: 0.0,
                clear: true,
            }),
        }
    }

    fn mix(&mut self, at: &Origin, value: &Mix) -> Result<Paint, ResolveError> {
        let [first, second] = value.operands.as_ref();
        let first = self.eval(at, first)?;
        let second = self.eval(at, second)?;
        check(at, Field::Ratio, value.ratio, |r| (0.0..=1.0).contains(&r))?;
        let (oklch, mixed) = match (first.clear, second.clear) {
            (true, true) => (first.oklch, 0.0),
            (false, true) => (first.oklch, first.alpha * value.ratio),
            (true, false) => (second.oklch, second.alpha * (1.0 - value.ratio)),
            (false, false) => {
                if first.alpha < 1.0 || second.alpha < 1.0 {
                    return Err(ResolveError::TranslucentMix { at: at.clone() });
                }
                (first.oklch.mix(value.ratio, second.oklch), 1.0)
            },
        };
        Ok(Paint {
            oklch,
            alpha: mixed * alpha(at, value.alpha)?,
            clear: false,
        })
    }
}

fn with_alpha(at: &Origin, target: Paint, value: Option<f64>) -> Result<Paint, ResolveError> {
    Ok(match value {
        Some(_) => Paint {
            alpha: alpha(at, value)?,
            clear: false,
            ..target
        },
        None => target,
    })
}

pub(crate) fn resolve_roles(
    painter: &mut Painter<'_>,
) -> Result<Scheme<ResolvedColor>, ResolveError> {
    let roles = painter.roles;
    roles.try_map(|role, _| painter.role(role).map(Paint::finish))
}
