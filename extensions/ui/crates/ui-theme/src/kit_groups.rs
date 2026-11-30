//! The token groups the Kit has no slot for: diff and syntax colours, the
//! extra colour roles, the layout scale and the surface shapes.

use systemprompt_theme::{
    AccentRole, DiffRole, InteractionRole, RadiusStep, Role, ScrollbarRole, SelectionRole,
    ShapeName, SpaceStep, StatusRole, SyntaxRole, TextRole, Tone,
};

use crate::ext::{DiffColors, ExtraColors, Layout, Shapes, Space, SyntaxColors};
use crate::fixed::{EDGE_OF_HAIRLINE, NOTCHED_SURFACES, SIDEBAR_WIDTH_IN_ROWS};
use crate::reader::Reader;

pub(crate) fn diff(r: &Reader<'_>) -> DiffColors {
    let c = |role| r.color(Role::Diff(role));
    DiffColors {
        added_bg: c(DiffRole::AddedBg),
        removed_bg: c(DiffRole::RemovedBg),
        added_fg: c(DiffRole::AddedFg),
        removed_fg: c(DiffRole::RemovedFg),
        hunk_bg: c(DiffRole::HunkBg),
    }
}

pub(crate) fn syntax(r: &Reader<'_>) -> SyntaxColors {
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

pub(crate) fn extra_colors(r: &Reader<'_>) -> ExtraColors {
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

pub(crate) fn layout(r: &Reader<'_>) -> Layout {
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
        row: r.row(),
        row_tall: r.row_tall(),
        min_hit_target: r.min_hit_target(),
        sidebar_width: r.row_tall() * SIDEBAR_WIDTH_IN_ROWS,
        // Why: the declaration has no rule width; the icon stroke is the
        // thinnest line it names.
        hairline: r.stroke(),
        edge: r.stroke() * EDGE_OF_HAIRLINE,
    }
}

// Why: Every surface draws the small radius on all four corners (native bar
// N5) unless NOTCHED_SURFACES turns the notch back on, when each takes the
// theme's shape, or the site card's notch for a theme without shapes. The
// brand mark always keeps its notch.
pub(crate) fn shapes(r: &Reader<'_>) -> Shapes {
    let notched = |step| {
        let (main, notch) = (r.radius(step), r.radius(RadiusStep::Xs));
        [main, notch, main, main]
    };
    let plain = [r.radius(RadiusStep::Sm); 4];
    let surface = |shape, step| {
        let declared = r.shape(shape).unwrap_or_else(|| notched(step));
        if NOTCHED_SURFACES { declared } else { plain }
    };
    Shapes {
        card: surface(ShapeName::Card, RadiusStep::Lg),
        dialog: surface(ShapeName::Dialog, RadiusStep::Lg),
        control: surface(ShapeName::Control, RadiusStep::Sm),
        brand_mark: r
            .shape(ShapeName::BrandMark)
            .unwrap_or_else(|| notched(RadiusStep::Md)),
    }
}
