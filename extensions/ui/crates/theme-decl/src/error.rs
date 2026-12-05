//! What a theme declaration can fail on when it is resolved, and where.
//!
//! Copyright (c) systemprompt.io — Business Source License 1.1.
//! See <https://systemprompt.io> for licensing details.

use std::fmt;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::decl_motion::{SceneName, SpringName};
use crate::decl_scale::{ElevationLevel, ShapeName};
use crate::names::{CssVar, RampName, TokenName};
use crate::roles::Role;

/// Which scheme of a theme.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema,
)]
#[serde(rename_all = "snake_case")]
pub enum SchemeName {
    Light,
    Dark,
}

impl fmt::Display for SchemeName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Light => "light",
            Self::Dark => "dark",
        })
    }
}

/// Where in a declaration a resolve error was found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Origin {
    Role(SchemeName, Role),
    Css(CssVar),
    Elevation(ElevationLevel),
    Spring(SpringName),
    Scene(SceneName),
    Stagger,
    DangerFill(SchemeName),
    Metric(&'static str),
    Shape(ShapeName),
    Extra(SchemeName, TokenName),
    Gradient(SchemeName, TokenName),
    Shadow(SchemeName, TokenName),
    Scale(&'static str, String),
    Motion(&'static str, TokenName),
}

impl fmt::Display for Origin {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Role(scheme, role) => write!(f, "{scheme} {role}"),
            Self::Css(name) => write!(f, "css {name}"),
            Self::Elevation(level) => write!(f, "elevation {level}"),
            Self::Spring(name) => write!(f, "motion spring {name}"),
            Self::Scene(name) => write!(f, "motion scene {name}"),
            Self::Stagger => f.write_str("motion stagger"),
            Self::DangerFill(scheme) => write!(f, "{scheme} danger fill"),
            Self::Metric(name) => write!(f, "metrics {name}"),
            Self::Shape(name) => write!(f, "shape {name}"),
            Self::Extra(scheme, name) => write!(f, "{scheme} extra {name}"),
            Self::Gradient(scheme, name) => write!(f, "{scheme} gradient {name}"),
            Self::Shadow(scheme, name) => write!(f, "{scheme} shadow {name}"),
            Self::Scale(group, name) => write!(f, "{group} {name}"),
            Self::Motion(group, name) => write!(f, "motion {group} {name}"),
        }
    }
}

/// The number a range check refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Field {
    Lightness,
    Chroma,
    Hue,
    Alpha,
    Ratio,
    Duration,
    Bounce,
    Angle,
    Position,
    Stops,
    Length,
    Size,
    ControlPoint,
}

/// Why a declaration does not resolve.
#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum ResolveError {
    #[error("theme schema {found} is not supported; this build reads {supported}")]
    UnsupportedSchema { found: u32, supported: u32 },
    #[error("{scheme}: role reference cycle {}", join(.path))]
    Cycle { scheme: SchemeName, path: Vec<Role> },
    #[error("{at}: no ramp named {ramp}")]
    UnknownRamp { at: Origin, ramp: RampName },
    #[error("{at}: ramp {ramp} has no step {step}")]
    UnknownStep {
        at: Origin,
        ramp: RampName,
        step: u16,
    },
    #[error("{at}: a mix operand is translucent")]
    TranslucentMix { at: Origin },
    #[error("{scheme}: extra colour reference cycle {}", join(.path))]
    ExtraCycle {
        scheme: SchemeName,
        path: Vec<TokenName>,
    },
    #[error("{at}: no extra colour named {extra}")]
    UnknownExtra { at: Origin, extra: TokenName },
    #[error("{at}: a role cannot refer to the extra colour {extra}")]
    ExtraInRole { at: Origin, extra: TokenName },
    #[error("{group} {name} is set in one scheme only")]
    SchemeMismatch {
        group: &'static str,
        name: TokenName,
    },
    #[error("{at}: no {kind} named {name}")]
    UnknownName {
        at: Origin,
        kind: &'static str,
        name: TokenName,
    },
    #[error("{group} {name} repeats a step of the fixed scale")]
    DuplicateStep {
        group: &'static str,
        name: TokenName,
    },
    #[error("{at}: {source}")]
    Spring {
        at: Origin,
        #[source]
        source: crate::spring::SpringError,
    },
    #[error("{at}: the theme declares no {what}")]
    Undeclared { at: Origin, what: &'static str },
    #[error("{at}: {field:?} {value} is out of range")]
    OutOfRange {
        at: Origin,
        field: Field,
        value: f64,
    },
}

fn join<T: ToString>(path: &[T]) -> String {
    path.iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join(" -> ")
}
