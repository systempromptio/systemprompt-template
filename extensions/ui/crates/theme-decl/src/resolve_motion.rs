//! Resolves the motion and shape groups added after the first schema: the
//! scene springs, the list stagger and the surface shapes. Each is optional,
//! so a declaration without one resolves to none.
//!
//! Copyright (c) systemprompt.io — Business Source License 1.1.
//! See <https://systemprompt.io> for licensing details.

use std::collections::BTreeMap;

use crate::decl_motion::{SceneSet, SpringDecl, Stagger};
use crate::decl_scale::{Corners, ShapeSet};
use crate::error::{Field, Origin, ResolveError};
use crate::names::TokenName;
use crate::paint::check;
use crate::spring::{SpringEasing, spring_css_linear};

pub(crate) fn spring(at: Origin, spring: &SpringDecl) -> Result<SpringEasing, ResolveError> {
    check(&at, Field::Duration, spring.duration, |d| {
        d > 0.0 && d < 1e4
    })?;
    check(&at, Field::Bounce, spring.bounce, |b| b > -1.0 && b < 1.0)?;
    spring_css_linear(spring.duration, spring.bounce)
        .map_err(|source| ResolveError::Spring { at, source })
}

pub(crate) fn scenes(
    scenes: Option<&SceneSet<SpringDecl>>,
) -> Result<Option<SceneSet<SpringEasing>>, ResolveError> {
    scenes
        .map(|set| set.try_map(|name, decl| spring(Origin::Scene(name), decl)))
        .transpose()
}

pub(crate) fn stagger(stagger: Option<Stagger>) -> Result<Option<Stagger>, ResolveError> {
    let Some(stagger) = stagger else {
        return Ok(None);
    };
    check(&Origin::Stagger, Field::Duration, stagger.step_ms, |ms| {
        ms > 0.0 && ms < 1e4
    })?;
    let step = stagger.step_ms;
    check(&Origin::Stagger, Field::Duration, stagger.cap_ms, |ms| {
        ms >= step && ms < 1e4
    })?;
    Ok(Some(stagger))
}

pub(crate) fn shapes(
    shapes: Option<&ShapeSet<TokenName>>,
    corners: &BTreeMap<TokenName, Corners>,
) -> Result<Option<ShapeSet<Corners>>, ResolveError> {
    shapes
        .map(|set| {
            set.try_map(|shape, name| {
                corners
                    .get(name)
                    .copied()
                    .ok_or_else(|| ResolveError::UnknownName {
                        at: Origin::Shape(shape),
                        kind: "corners",
                        name: name.clone(),
                    })
            })
        })
        .transpose()
}
