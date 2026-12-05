//! The targets a `--sp-*` custom property in the alias table may name.
//!
//! Copyright (c) systemprompt.io — Business Source License 1.1.
//! See <https://systemprompt.io> for licensing details.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::decl_motion::{LoopName, SceneName, SpringName};
use crate::decl_scale::{
    ControlSize, ElevationLevel, FontRole, GlyphStep, LeadingStep, RadiusStep, SpaceStep, TypeStep,
    WeightStep,
};
use crate::names::{RampName, TokenName};
use crate::roles::Role;

/// What a `--sp-*` custom property stands for.
///
/// `spring` is a spring's settle
/// duration and `spring_easing` its `linear()` easing; `scene` and
/// `scene_easing` the same for a scene spring; `stagger` a list stagger's
/// step or cap in ms; `danger_fill` the declared danger fill. A theme that
/// declares no scenes, stagger or danger fill refuses an alias to one.
/// `layout` is a layout constant written in px and `z` a stacking index
/// written as an integer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum CssTarget {
    Role(Role),
    Ramp(RampTarget),
    Extra(TokenName),
    Gradient(TokenName),
    Channels(ChannelTarget),
    Space(SpaceStep),
    SpaceExtra(TokenName),
    Radius(RadiusStep),
    RadiusExtra(TokenName),
    Corners(TokenName),
    Shadow(ElevationLevel),
    NamedShadow(TokenName),
    Spring(SpringName),
    SpringEasing(SpringName),
    Scene(SceneName),
    SceneEasing(SceneName),
    Stagger(StaggerPart),
    DangerFill,
    Loop(LoopName),
    Duration(TokenName),
    Easing(TokenName),
    Transition(TokenName),
    Font(FontRole),
    Size(TypeStep),
    SizeExtra(TokenName),
    Weight(WeightStep),
    Leading(LeadingStep),
    Tracking(TokenName),
    Glyph(GlyphStep),
    Control(ControlSize),
    Layout(TokenName),
    Z(TokenName),
}

/// Which number of a list stagger an alias names.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum StaggerPart {
    Step,
    Cap,
}

/// A ramp step named by a CSS alias.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RampTarget {
    pub ramp: RampName,
    pub step: u16,
}

/// A colour written as bare channels, for CSS that builds its own colour.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ChannelTarget {
    pub of: PaintName,
    pub form: ChannelForm,
}

/// A role or an extra colour, by name.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(untagged, deny_unknown_fields)]
pub enum PaintName {
    Role { role: Role },
    Extra { extra: TokenName },
}

/// How channels are written: `rgb` as `r, g, b` bytes, `hsl` as
/// `h, s%, l%`, `hue` as the HSL hue in degrees.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ChannelForm {
    Rgb,
    Hsl,
    Hue,
}
