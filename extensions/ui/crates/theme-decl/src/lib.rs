//! `systemprompt-theme-decl`: theme data and the pure functions over it, free
//! of any window toolkit.
//!
//! A brand's theme is one [`ThemeDecl`], read from JSON and authored in
//! OKLCH. [`resolve`] follows its references and converts every colour to
//! sRGB, [`validate`] checks the contrast pair table in both schemes and
//! the theme's contrast waivers, [`css_table`] writes the `--sp-*` alias
//! table as text,
//! [`spring_css_linear`] bakes a motion spring into a CSS easing (each
//! spring is one motion token, run natively and read on the web as that
//! easing), and
//! [`digest`] names the declaration so every generated artefact can report
//! the same value. [`theme_schema`] is the JSON schema theme files are
//! written against. The crate depends on no other workspace crate and has no
//! features, so a generator links it and nothing else.
//!
//! Copyright (c) systemprompt.io — Business Source License 1.1.
//! See <https://systemprompt.io> for licensing details.

mod color;
mod css;
mod css_target;
mod css_text;
mod decl;
mod decl_motion;
mod decl_scale;
mod digest;
mod error;
mod metrics;
mod names;
mod paint;
mod pairs;
mod resolve;
mod resolve_motion;
mod resolve_style;
mod roles;
mod spring;
mod validate;
mod waiver;

pub use color::{AA_LARGE, AA_TEXT, Oklch, Rgba, contrast_ratio};
pub use css::{CssRow, css_table};
pub use css_target::{ChannelForm, ChannelTarget, CssTarget, PaintName, RampTarget, StaggerPart};
pub use decl::{
    ColorKeyword, ColorValue, ExtraRef, Literal, Mix, PerScheme, Ramp, RampRef, RampStep, RoleRef,
    Schemes, THEME_SCHEMA_VERSION, ThemeDecl,
};
pub use decl_motion::{
    CubicBezier, Easing, EasingKeyword, LoopDecl, LoopName, LoopSet, MotionDecl, SceneName,
    SceneSet, SpringDecl, SpringName, SpringSet, Stagger, Transition,
};
pub use decl_scale::{
    ControlScale, ControlSize, Corners, ElevationLevel, ElevationScale, FluidSize, FontFamilies,
    FontRole, FontSize, GlyphScale, GlyphStep, GlyphsDecl, Gradient, GradientStop, LeadingScale,
    LeadingStep, MetricsDecl, RadiusScale, RadiusStep, Shadow, ShadowLayer, ShapeName, ShapeSet,
    SpaceScale, SpaceStep, TypeDecl, TypeScale, TypeStep, WeightScale, WeightStep,
};
pub use digest::{canonical_json, digest, theme_schema};
pub use error::{Field, Origin, ResolveError, SchemeName};
pub use names::{CssVar, IsoDate, NameError, RampName, ThemeId, TokenName};
pub use pairs::contrast_pairs;
pub use resolve::{
    ResolvedColor, ResolvedGradient, ResolvedShadow, ResolvedTheme, ResolvedType, resolve,
};
pub use roles::{
    AccentRole, AccentRoles, BorderRole, BorderRoles, ControlRole, ControlRoles, DiffRole,
    DiffRoles, IconRole, IconRoles, InteractionRole, InteractionRoles, Role, Scheme, ScrollbarRole,
    ScrollbarRoles, SelectionRole, SelectionRoles, StatusRole, StatusRoles, StatusSet, SurfaceRole,
    SurfaceRoles, SyntaxRole, SyntaxRoles, TextRole, TextRoles, Tone, UnknownRole,
};
pub use spring::{SpringEasing, SpringError, spring_css_linear};
pub use validate::{
    ContrastPair, DANGER_FILL_TEXT, PairKind, Report, Shortfall, Violation, Waived,
    danger_fill_ratio, measure, validate,
};
pub use waiver::Waiver;
