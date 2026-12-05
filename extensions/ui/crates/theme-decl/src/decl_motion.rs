//! Motion in the declaration: springs, loops, and the plain durations,
//! cubic-bezier easings and composite transitions the web names.
//!
//! Springs are the motion every surface shares. The web also names plain
//! durations and curves that are not springs; they are data here so the
//! generated CSS needs no hand-typed value, and a transition is a duration
//! name and an easing name, so it cannot drift from either.
//!
//! Each spring is one motion token in both forms: a native toolkit runs the
//! spring, and the web reads the same spring baked into a `linear()` easing
//! with its settle duration. A spring overshoots only when it declares a
//! bounce above zero, and a web curve only when it declares `bounce: true`;
//! `validate` refuses a curve that overshoots without saying so. The scene
//! springs (a page slide, a dock resolving) and the list stagger are groups
//! added after the first schema, so an older file without them still reads.
//!
//! Copyright (c) systemprompt.io — Business Source License 1.1.
//! See <https://systemprompt.io> for licensing details.

use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::names::{TokenName, closed_set};

closed_set!(SpringSet, SpringName {
    control => Control, hover => Hover, press => Press, overlay => Overlay,
    disclosure => Disclosure, reflow => Reflow, morph => Morph,
});
closed_set!(LoopSet, LoopName { pulse => Pulse });
closed_set!(SceneSet, SceneName { page_slide => PageSlide, dock_resolve => DockResolve });

/// A spring by perceptual duration in seconds and bounce in (-1, 1).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SpringDecl {
    pub duration: f64,
    pub bounce: f64,
}

impl SpringDecl {
    #[must_use]
    pub fn overshoots(self) -> bool {
        self.bounce > 0.0
    }
}

/// A list entrance stagger in milliseconds: each item starts `step_ms` after
/// the one before, and no item starts later than `cap_ms` after the first.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Stagger {
    pub step_ms: f64,
    pub cap_ms: f64,
}

impl Stagger {
    #[must_use]
    pub fn delay_ms(self, index: usize) -> f64 {
        let index = u32::try_from(index).unwrap_or(u32::MAX);
        (self.step_ms * f64::from(index)).min(self.cap_ms)
    }
}

/// A repeating motion with its period in seconds.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct LoopDecl {
    pub period: f64,
}

/// The named springs and loops, and the web's plain timing names: durations
/// in milliseconds, easings, and transitions built from the two.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct MotionDecl {
    pub springs: SpringSet<SpringDecl>,
    pub loops: LoopSet<LoopDecl>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub durations: BTreeMap<TokenName, f64>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub easings: BTreeMap<TokenName, Easing>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub transitions: BTreeMap<TokenName, Transition>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scenes: Option<SceneSet<SpringDecl>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stagger: Option<Stagger>,
}

/// A CSS easing that is not a spring.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(untagged)]
pub enum Easing {
    Keyword(EasingKeyword),
    CubicBezier(CubicBezier),
}

impl Easing {
    #[must_use]
    pub fn overshoots(self) -> bool {
        match self {
            Self::Keyword(_) => false,
            Self::CubicBezier(curve) => curve.overshoots(),
        }
    }

    #[must_use]
    pub const fn declares_bounce(self) -> bool {
        match self {
            Self::Keyword(_) => false,
            Self::CubicBezier(curve) => curve.bounce,
        }
    }
}

/// The CSS easing keywords.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum EasingKeyword {
    Linear,
    Ease,
    EaseIn,
    EaseOut,
    EaseInOut,
}

impl EasingKeyword {
    #[must_use]
    pub const fn css(self) -> &'static str {
        match self {
            Self::Linear => "linear",
            Self::Ease => "ease",
            Self::EaseIn => "ease-in",
            Self::EaseOut => "ease-out",
            Self::EaseInOut => "ease-in-out",
        }
    }
}

/// `cubic-bezier(x1, y1, x2, y2)`; both x values lie in [0, 1]. A y value
/// outside [0, 1] overshoots, which the curve must declare with `bounce`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CubicBezier {
    pub cubic_bezier: [f64; 4],
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub bounce: bool,
}

impl CubicBezier {
    #[must_use]
    pub fn overshoots(self) -> bool {
        let [_, y1, _, y2] = self.cubic_bezier;
        [y1, y2].iter().any(|y| !(0.0..=1.0).contains(y))
    }
}
/// A transition as a named duration and a named easing.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Transition {
    pub duration: TokenName,
    pub easing: TokenName,
}
