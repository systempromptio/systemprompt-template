//! Every `rune_kit::Kit` field and every extension group, set from tokens.
//! Nothing starts from `Kit::neutral` or `Kit::from_palette`. Where a kit
//! metric struct has a field no token covers, that field keeps Rune's own
//! built-in value through `..X::kit(&kit)`; the fields that have a token are
//! set from it.

use rune::{Color, Family, TextStyle};
use rune_kit::{Elevation, Kit, Metrics, Palette, Radius, StateColors, Type, glyphs};
use systemprompt_theme_decl::{
    AccentRole, BorderRole, ControlRole, ElevationLevel, FontRole, GlyphStep, IconRole,
    InteractionRole, LeadingStep, RadiusStep, Role, StatusRole, SurfaceRole, TextRole, Tone,
    TypeStep, WeightStep,
};

use crate::chart::chart_colors;
use crate::ext::{Headings, Icons, Tokens};
use crate::fixed::CONTROL_RADIUS;
use crate::kit_groups::{density, diff, extra_colors, layout, shapes, syntax};
use crate::kit_metrics::{TouchVariant, metrics};
use crate::kit_motion::{kit_motion, motion};
use crate::materials::{effects, materials};
use crate::phone::phone_colors;
use crate::reader::{PAGE, Reader};

#[derive(Debug, Clone, Copy)]
pub(crate) struct Families {
    pub(crate) ui: Family,
    pub(crate) brand: Family,
    pub(crate) mono: Family,
    pub(crate) scale: f32,
}

pub(crate) fn build(
    r: &Reader<'_>,
    families: Families,
    dark: bool,
    accent: Option<Color>,
) -> Tokens {
    let page = r.color(PAGE);
    let mut kit = Kit {
        dark,
        c: palette(r),
        elevation: elevation(r),
        glyph: glyphs::DEFAULT,
        ty: type_scale(r, families),
        radius: radius(r),
        motion: kit_motion(),
        blend_over: Some(page),
        ring: None,
        invalid_text: false,
        forced: None,
        metrics: Metrics::default(),
    };
    if let Some(accent) = accent {
        crate::accent::follow(&mut kit, accent);
    }
    crate::text::scale_type(&mut kit.ty, families.scale);
    let mut headings = headings(r, families);
    crate::text::scale_headings(&mut headings, families.scale);
    kit.metrics = metrics(r, &kit);
    let material = materials(&kit);
    let effects = effects(&kit);
    let syntax = syntax(r);
    let chart = chart_colors(&kit);
    let phone = phone_colors(r, &kit.c);
    let layout = layout(r);
    Tokens {
        kit,
        material,
        effects,
        diff: diff(r),
        syntax,
        chart,
        colors: extra_colors(r),
        motion: motion(r),
        headings,
        hit_floor: layout.space.none,
        layout,
        density: density(r),
        icons: Icons {
            set: r.icon_set(),
            sm: r.glyph(GlyphStep::Sm),
            md: r.glyph(GlyphStep::Md),
            lg: r.glyph(GlyphStep::Lg),
            stroke: r.stroke(),
        },
        corners: r.corners(),
        shapes: shapes(r),
        phone,
        touch: TouchVariant::default(),
    }
}

fn state(r: &Reader<'_>, tone: Tone) -> StateColors {
    let c = |role| r.color(Role::Status(tone, role));
    StateColors {
        bg: c(StatusRole::Bg),
        fg: c(StatusRole::Fg),
        border: c(StatusRole::Border),
        icon: c(StatusRole::Solid),
    }
}

#[expect(
    clippy::too_many_lines,
    reason = "rune-kit's Palette is one struct literal of every colour role it reads"
)]
fn palette(r: &Reader<'_>) -> Palette {
    let surface = |k| r.color(Role::Surface(k));
    let text = |k| r.color(Role::Text(k));
    let icon = |k| r.color(Role::Icon(k));
    let border = |k| r.color(Role::Border(k));
    let interaction = |k| r.color(Role::Interaction(k));
    let accent = |k| r.color(Role::Accent(k));
    let control = |k| r.color(Role::Control(k));
    let raised = surface(SurfaceRole::Raised);
    let ink = text(TextRole::Primary);
    Palette {
        page: surface(SurfaceRole::App),
        bg_base: surface(SurfaceRole::Panel),
        bg_deep: surface(SurfaceRole::Sunken),
        layer_01: raised,
        layer_02: surface(SurfaceRole::Hover),
        layer_03: surface(SurfaceRole::Active),
        layer_04: surface(SurfaceRole::Selected),
        bg_inverse: ink,
        // Why: rune-kit paints the submit button and the icon button's
        // submit and contrast variants on bg_icon_button_contrast, and the
        // contrast button on bg_contrast, both with white text, so both are
        // the accent fill step (ruling F-D12), never the inverse ink.
        bg_contrast: accent(AccentRole::Fill),
        bg_button_neutral: control(ControlRole::Background),
        bg_icon_button_contrast: accent(AccentRole::Fill),
        // Why: white text clears AA only on the fill step. The sheen and the
        // hover are straight-alpha brand overlays on it, kept at 0.04 so text
        // under both still measures 4.5:1 in the dark scheme.
        bg_accent: accent(AccentRole::Fill),
        submit_highlight: accent(AccentRole::Hover).alpha(0.04),
        submit_hover: accent(AccentRole::Active).alpha(0.04),
        submit_fg: text(TextRole::OnAccent),
        submit_icon: icon(IconRole::OnAccent),
        text_base: ink,
        text_muted: text(TextRole::Secondary),
        text_faint: control(ControlRole::Placeholder),
        text_inverse: raised,
        text_contrast: text(TextRole::OnAccent),
        text_accent: text(TextRole::Accent),
        icon_base: icon(IconRole::Primary),
        icon_muted: icon(IconRole::Secondary),
        icon_faint: icon(IconRole::Muted),
        icon_inverse: raised,
        icon_contrast: icon(IconRole::OnAccent),
        icon_accent: icon(IconRole::Accent),
        border_muted: border(BorderRole::Subtle),
        border_base: border(BorderRole::Divider),
        border_strong: border(BorderRole::Strong),
        border_focus: border(BorderRole::Focus),
        hover: interaction(InteractionRole::Hover),
        pressed: interaction(InteractionRole::Press),
        // Why: these lie over the accent fill (pressed submit, hovered
        // checked radio and switch), where the neutral overlays would lift
        // the dark fill under white text below AA.
        contrast_hover: accent(AccentRole::Active).alpha(0.04),
        contrast_pressed: accent(AccentRole::Active).alpha(0.06),
        scrim: surface(SurfaceRole::Overlay),
        depth_top: raised,
        depth_bottom: surface(SurfaceRole::Panel),
        white: Color::WHITE,
        black: Color::BLACK,
        knob: control(ControlRole::Thumb),
        knob_on: text(TextRole::OnAccent),
        success: state(r, Tone::Success),
        warning: state(r, Tone::Warning),
        danger: state(r, Tone::Danger),
        info: state(r, Tone::Info),
        surface_base: control(ControlRole::Background),
        surface_weak: surface(SurfaceRole::Sunken),
        surface_hover: surface(SurfaceRole::Hover),
        surface_raised: raised,
        surface_raised_base: raised,
        surface_raised_hover: surface(SurfaceRole::Hover),
        surface_float: ink,
        surface_disabled: interaction(InteractionRole::Disabled),
        // Why: rune-kit draws a resting checkbox, switch track and boxed
        // field with this edge alone, so it is the control edge that reaches
        // 3:1, never the subtle divider a control vanishes on.
        border_weak: control(ControlRole::Border),
        border_hover: border(BorderRole::Strong),
        border_active: accent(AccentRole::Base),
        border_disabled: border(BorderRole::Subtle),
        text_strong: ink,
        text_weak: text(TextRole::Muted),
        text_invert_strong: raised,
        icon_weaker: icon(IconRole::Muted),
        std_border: control(ControlRole::Border),
        std_icon: icon(IconRole::Secondary),
        std_icon_invert: raised,
        std_icon_strong: icon(IconRole::Primary),
        std_text: control(ControlRole::Foreground),
    }
}

fn elevation(r: &Reader<'_>) -> Elevation {
    let xs = r.shadows(ElevationLevel::Xs);
    let mut elevation = Elevation::default();
    elevation.raised = r.shadows(ElevationLevel::Sm);
    elevation.floating = r.shadows(ElevationLevel::Lg);
    elevation.overlay = r.shadows(ElevationLevel::Xl);
    elevation.button_neutral.clone_from(&xs);
    elevation.button_contrast.clone_from(&xs);
    elevation.elements.clone_from(&xs);
    elevation.switch_off.clone_from(&xs);
    elevation.switch_on.clone_from(&xs);
    elevation.md = r.shadows(ElevationLevel::Md);
    elevation.knob = r.shadows(ElevationLevel::Sm);
    elevation.with_input(xs)
}

fn style(r: &Reader<'_>, size: TypeStep, weight: WeightStep, leading: LeadingStep) -> TextStyle {
    let points = r.size(size);
    TextStyle::new(points, r.weight(weight)).lh(points * r.leading(leading))
}

fn type_scale(r: &Reader<'_>, families: Families) -> Type {
    let ui = |size, weight, leading| style(r, size, weight, leading).family(families.ui);
    r.family(FontRole::Ui);
    r.family(FontRole::Mono);
    let normal = WeightStep::Normal;
    let medium = WeightStep::Medium;
    Type {
        ui: ui(TypeStep::Body, normal, LeadingStep::Normal),
        ui_medium: ui(TypeStep::Body, medium, LeadingStep::Normal),
        ui_compact: ui(TypeStep::Body, normal, LeadingStep::Snug),
        small: ui(TypeStep::Caption, normal, LeadingStep::Snug),
        small_medium: ui(TypeStep::Caption, medium, LeadingStep::Snug),
        body: ui(TypeStep::BodyLarge, normal, LeadingStep::Normal),
        body_medium: ui(TypeStep::BodyLarge, medium, LeadingStep::Normal),
        text_small: ui(TypeStep::Small, normal, LeadingStep::Normal),
        text_small_medium: ui(TypeStep::Small, medium, LeadingStep::Normal),
        text_xsmall: ui(TypeStep::Caption, normal, LeadingStep::Normal),
        text_xsmall_medium: ui(TypeStep::Caption, medium, LeadingStep::Normal),
        mono: style(r, TypeStep::Mono, normal, LeadingStep::Normal).family(families.mono),
    }
}

// Why: headings draw in the interface face like the rest of the interface
// (decision 18); the declared display family is the web console's. Only the
// wordmark keeps the brand face.
fn headings(r: &Reader<'_>, families: Families) -> Headings {
    r.family(FontRole::Display);
    let display = |size, weight, leading| style(r, size, weight, leading).family(families.ui);
    Headings {
        title: display(TypeStep::Title, WeightStep::Semibold, LeadingStep::Snug),
        heading: display(TypeStep::Heading, WeightStep::Bold, LeadingStep::Tight),
        display: display(TypeStep::Display, WeightStep::Bold, LeadingStep::Tight),
        // Why: reading copy at the body step, 13 to 14 points on a desktop
        // (native bar N9); the larger step is the web console's.
        prose: style(r, TypeStep::Body, WeightStep::Normal, LeadingStep::Relaxed)
            .family(families.ui),
        // Why: the product name beside the brand mark, at the body step and
        // leading so it centres in the same row as the interface text.
        wordmark: style(r, TypeStep::Body, WeightStep::Semibold, LeadingStep::Normal)
            .family(families.brand),
    }
}

fn radius(r: &Reader<'_>) -> Radius {
    Radius {
        xs: r.radius(RadiusStep::Xs),
        // Why: the step every control reads is the native control radius
        // (fixed.rs); the declared `sm` is the web console's.
        sm: CONTROL_RADIUS,
        md: r.radius(RadiusStep::Md),
        lg: r.radius(RadiusStep::Lg),
        xl: r.radius(RadiusStep::Xl),
    }
}
