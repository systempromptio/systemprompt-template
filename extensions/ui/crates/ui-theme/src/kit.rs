//! Every `rune_kit::Kit` field and every extension group, set from tokens.
//! Nothing starts from `Kit::neutral` or `Kit::from_palette`. Where a kit
//! metric struct has a field no token covers, that field keeps Rune's own
//! built-in value through `..X::kit(&kit)`; the fields that have a token are
//! set from it.

use rune::{Anim, Color, Family, TextStyle};
use rune_kit::{
    ButtonMetrics, BySize, CheckboxColors, DialogMetrics, Elevation, FieldMetrics,
    IconButtonMetrics, KeybindMetrics, Kit, MenuMetrics, Metrics, Palette, PopupRowMetrics,
    ProgressMetrics, Radius, SegmentedMetrics, SelectMetrics, StateColors, TextAreaMetrics, Type,
    glyphs,
};
use systemprompt_theme::{
    AccentRole, BorderRole, ControlRole, ControlSize, DiffRole, ElevationLevel, FontRole,
    GlyphStep, IconRole, InteractionRole, LeadingStep, LoopName, RadiusStep, Role, ScrollbarRole,
    SelectionRole, SpaceStep, SpringName, StatusRole, SurfaceRole, SyntaxRole, TextRole, Tone,
    TypeStep, WeightStep,
};

use crate::ext::{
    DiffColors, ExtraColors, Headings, Icons, Layout, Motion, Space, SyntaxColors, Tokens,
};
use crate::reader::{PAGE, Reader};

#[derive(Debug, Clone, Copy)]
pub(crate) struct Families {
    pub(crate) ui: Family,
    pub(crate) display: Family,
}

pub(crate) fn build(r: &Reader<'_>, families: Families, dark: bool) -> Tokens {
    let page = r.color(PAGE);
    let mut kit = Kit {
        dark,
        c: palette(r),
        elevation: elevation(r),
        glyph: glyphs::DEFAULT,
        ty: type_scale(r, families),
        radius: radius(r),
        motion: kit_motion(r),
        blend_over: Some(page),
        ring: None,
        invalid_text: false,
        forced: None,
        metrics: Metrics::default(),
    };
    kit.metrics = metrics(r, &kit);
    Tokens {
        kit,
        diff: diff(r),
        syntax: syntax(r),
        colors: extra_colors(r),
        motion: motion(r),
        headings: headings(r, families),
        layout: layout(r),
        icons: Icons {
            set: r.icon_set(),
            sm: r.glyph(GlyphStep::Sm),
            md: r.glyph(GlyphStep::Md),
            lg: r.glyph(GlyphStep::Lg),
            stroke: r.stroke(),
        },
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
        bg_contrast: ink,
        bg_button_neutral: control(ControlRole::Background),
        bg_icon_button_contrast: ink,
        bg_accent: accent(AccentRole::Base),
        submit_highlight: accent(AccentRole::Hover),
        submit_hover: accent(AccentRole::Active),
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
        contrast_hover: interaction(InteractionRole::Hover),
        contrast_pressed: interaction(InteractionRole::Press),
        scrim: surface(SurfaceRole::Overlay),
        depth_top: raised,
        depth_bottom: surface(SurfaceRole::Panel),
        white: Color::WHITE,
        black: Color::BLACK,
        knob: control(ControlRole::Thumb),
        knob_on: control(ControlRole::Thumb),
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
        border_weak: border(BorderRole::Subtle),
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
        mono: style(r, TypeStep::Mono, normal, LeadingStep::Normal).family(Family::SystemMono),
    }
}

fn headings(r: &Reader<'_>, families: Families) -> Headings {
    r.family(FontRole::Display);
    let display = |size, weight, leading| style(r, size, weight, leading).family(families.display);
    Headings {
        title: display(TypeStep::Title, WeightStep::Semibold, LeadingStep::Snug),
        heading: display(TypeStep::Heading, WeightStep::Bold, LeadingStep::Tight),
        display: display(TypeStep::Display, WeightStep::Bold, LeadingStep::Tight),
        prose: style(
            r,
            TypeStep::BodyLarge,
            WeightStep::Normal,
            LeadingStep::Relaxed,
        )
        .family(families.ui),
    }
}

fn radius(r: &Reader<'_>) -> Radius {
    Radius {
        xs: r.radius(RadiusStep::Xs),
        sm: r.radius(RadiusStep::Sm),
        md: r.radius(RadiusStep::Md),
        lg: r.radius(RadiusStep::Lg),
        xl: r.radius(RadiusStep::Xl),
    }
}

fn kit_motion(r: &Reader<'_>) -> rune_kit::Motion {
    let hover = Anim::from(r.spring(SpringName::Hover));
    let press = Anim::from(r.spring(SpringName::Press));
    rune_kit::Motion {
        control: r.spring(SpringName::Control),
        overlay: r.spring(SpringName::Overlay),
        disclosure: r.spring(SpringName::Disclosure),
        hover: Some((hover, hover)),
        press: Some((press, press)),
    }
}

fn motion(r: &Reader<'_>) -> Motion {
    Motion {
        control: r.spring(SpringName::Control),
        hover: r.spring(SpringName::Hover),
        press: r.spring(SpringName::Press),
        overlay: r.spring(SpringName::Overlay),
        disclosure: r.spring(SpringName::Disclosure),
        reflow: r.spring(SpringName::Reflow),
        morph: r.spring(SpringName::Morph),
        pulse_period: r.period(LoopName::Pulse),
    }
}

// Why: Rune sizes controls in five steps and the declaration in three. The
// two outer steps sit one `space.xs` beyond the declared ends, so the scale
// keeps its spacing and every step still comes from tokens.
fn by_size<T>(r: &Reader<'_>, at: impl Fn(f32, f32, f32, f32) -> T) -> BySize<T> {
    let gap = r.space(SpaceStep::Xs);
    let (sm, md, lg) = (
        r.control(ControlSize::Sm),
        r.control(ControlSize::Md),
        r.control(ControlSize::Lg),
    );
    let (pad_sm, pad_md, pad_lg) = (
        r.space(SpaceStep::Sm),
        r.space(SpaceStep::Md),
        r.space(SpaceStep::Lg),
    );
    let (radius_sm, radius_md, radius_lg) = (
        r.radius(RadiusStep::Sm),
        r.radius(RadiusStep::Md),
        r.radius(RadiusStep::Lg),
    );
    let (glyph_sm, glyph_md, glyph_lg) = (
        r.glyph(GlyphStep::Sm),
        r.glyph(GlyphStep::Md),
        r.glyph(GlyphStep::Lg),
    );
    BySize {
        mini: at(sm - gap, pad_sm, radius_sm, glyph_sm),
        small: at(sm, pad_sm, radius_sm, glyph_sm),
        regular: at(md, pad_md, radius_md, glyph_md),
        large: at(lg, pad_md, radius_md, glyph_md),
        extra_large: at(lg + gap, pad_lg, radius_lg, glyph_lg),
    }
}

fn metrics(r: &Reader<'_>, kit: &Kit) -> Metrics {
    let control = |role| r.color(Role::Control(role));
    Metrics {
        button: Some(by_size(r, |height, padding_x, radius, icon| {
            ButtonMetrics {
                height,
                padding_x,
                radius,
                icon,
            }
        })),
        icon_button: Some(by_size(r, |size, _, radius, icon| IconButtonMetrics {
            size,
            radius,
            icon,
        })),
        field: Some(FieldMetrics {
            height: r.control(ControlSize::Md),
            large_height: r.control(ControlSize::Lg),
            padding_x: r.space(SpaceStep::Xs),
            radius: r.radius(RadiusStep::Md),
            ..FieldMetrics::kit(kit)
        }),
        text_area: Some(TextAreaMetrics {
            style: kit.ty.ui,
            padding: r.space(SpaceStep::Xs),
        }),
        checkbox: Some(CheckboxColors {
            fill: control(ControlRole::Checked),
            border: control(ControlRole::Border),
            mark: control(ControlRole::OnChecked),
        }),
        segmented: Some(SegmentedMetrics {
            height: r.control(ControlSize::Sm),
            padding_x: r.space(SpaceStep::Sm),
            radius: r.radius(RadiusStep::Md),
            ..SegmentedMetrics::kit(kit)
        }),
        disclosure_header_height: Some(r.row()),
        progress: Some(ProgressMetrics {
            fill_radius: r.radius(RadiusStep::Full),
            ..ProgressMetrics::kit(kit)
        }),
        keybind: Some(KeybindMetrics {
            height: r.glyph(GlyphStep::Md),
            radius: r.radius(RadiusStep::Xs),
            label: kit.ty.small_medium,
            border_color: kit.c.border_base,
            ..KeybindMetrics::kit(kit)
        }),
        dialog: Some(DialogMetrics {
            radius: r.radius(RadiusStep::Lg),
            padding: r.space(SpaceStep::Md),
            ..DialogMetrics::kit(kit)
        }),
        popup_row: Some(PopupRowMetrics {
            height: r.row(),
            radius: r.radius(RadiusStep::Sm),
        }),
        select: Some(SelectMetrics {
            chevron: r.glyph(GlyphStep::Md),
            chevron_box: r.glyph(GlyphStep::Lg),
        }),
        menu: Some(MenuMetrics {
            padding: r.space(SpaceStep::Xxs),
            standard_padding: r.space(SpaceStep::Xs),
            separator_above: r.space(SpaceStep::Xxs),
            separator_below: r.space(SpaceStep::Xxs),
            standard_separator_above: r.space(SpaceStep::Xs),
            standard_separator_below: r.space(SpaceStep::Xs),
            ..MenuMetrics::kit(kit)
        }),
        ..Metrics::default()
    }
}

fn diff(r: &Reader<'_>) -> DiffColors {
    let c = |role| r.color(Role::Diff(role));
    DiffColors {
        added_bg: c(DiffRole::AddedBg),
        removed_bg: c(DiffRole::RemovedBg),
        added_fg: c(DiffRole::AddedFg),
        removed_fg: c(DiffRole::RemovedFg),
        hunk_bg: c(DiffRole::HunkBg),
    }
}

fn syntax(r: &Reader<'_>) -> SyntaxColors {
    let c = |role| r.color(Role::Syntax(role));
    SyntaxColors {
        keyword: c(SyntaxRole::Keyword),
        string: c(SyntaxRole::String),
        comment: c(SyntaxRole::Comment),
        function: c(SyntaxRole::Function),
        type_name: c(SyntaxRole::TypeName),
        number: c(SyntaxRole::Number),
        constant: c(SyntaxRole::Constant),
        operator: c(SyntaxRole::Operator),
        punctuation: c(SyntaxRole::Punctuation),
        variable: c(SyntaxRole::Variable),
        property: c(SyntaxRole::Property),
        tag: c(SyntaxRole::Tag),
        attribute: c(SyntaxRole::Attribute),
    }
}

fn extra_colors(r: &Reader<'_>) -> ExtraColors {
    let on_solid = |tone| r.color(Role::Status(tone, StatusRole::OnSolid));
    let scrollbar = |role| r.color(Role::Scrollbar(role));
    ExtraColors {
        text_disabled: r.color(Role::Text(TextRole::Disabled)),
        interaction_selected: r.color(Role::Interaction(InteractionRole::Selected)),
        accent_subtle: r.color(Role::Accent(AccentRole::Subtle)),
        selection: r.color(Role::Selection(SelectionRole::Background)),
        scrollbar_thumb: scrollbar(ScrollbarRole::Thumb),
        scrollbar_thumb_hover: scrollbar(ScrollbarRole::ThumbHover),
        scrollbar_track: scrollbar(ScrollbarRole::Track),
        success_on_solid: on_solid(Tone::Success),
        warning_on_solid: on_solid(Tone::Warning),
        danger_on_solid: on_solid(Tone::Danger),
        info_on_solid: on_solid(Tone::Info),
    }
}

fn layout(r: &Reader<'_>) -> Layout {
    let s = |step| r.space(step);
    Layout {
        space: Space {
            none: s(SpaceStep::None),
            xxs: s(SpaceStep::Xxs),
            xs: s(SpaceStep::Xs),
            sm: s(SpaceStep::Sm),
            md: s(SpaceStep::Md),
            lg: s(SpaceStep::Lg),
            xl: s(SpaceStep::Xl),
            xxl: s(SpaceStep::Xxl),
            xxxl: s(SpaceStep::Xxxl),
        },
        radius_none: r.radius(RadiusStep::None),
        radius_full: r.radius(RadiusStep::Full),
        row_tall: r.row_tall(),
        min_hit_target: r.min_hit_target(),
    }
}
