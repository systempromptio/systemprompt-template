//! The token groups the Kit has no slot for: diff and syntax colours, the
//! extra colour roles, the layout scale and the surface shapes.

use systemprompt_theme_decl::{
    AccentRole, DiffRole, InteractionRole, RadiusStep, Role, ScrollbarRole, SelectionRole,
    ShapeName, SpaceStep, StatusRole, SyntaxRole, TextRole, Tone,
};

use crate::ext::{Density, DiffColors, ExtraColors, Layout, Rows, Shapes, Space, SyntaxColors};
use crate::fixed::{
    CONTROL_RADIUS, DESKTOP_ROW_MAX, DESKTOP_ROW_MIN, EDGE_OF_HAIRLINE, NOTCHED_SURFACES,
    READING_IN_ROWS, SHEET_SHARE, SHEET_SHARE_KEY, SIDEBAR_WIDTH_IN_ROWS, SURFACE_RADIUS,
    TOUCH_MIN,
};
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
        control_radius: CONTROL_RADIUS,
        surface_radius: SURFACE_RADIUS,
        // Why: the declaration has no rule width; a rule and a box's edge are
        // both half the icon stroke, one point, so a pane divider, a row
        // separator and a field's edge are one hairline and never a bar.
        hairline: r.stroke() * EDGE_OF_HAIRLINE,
        edge: r.stroke() * EDGE_OF_HAIRLINE,
        reading_width: r
            .reading_width()
            .unwrap_or_else(|| r.row_tall() * READING_IN_ROWS),
        sheet_share: r.layout_constant(SHEET_SHARE_KEY).unwrap_or(SHEET_SHARE),
    }
}

// Why: the declared row clamped to a tool's 28 to 32 points.
pub(crate) fn desktop_row(r: &Reader<'_>) -> f32 {
    r.row().clamp(DESKTOP_ROW_MIN, DESKTOP_ROW_MAX)
}

pub(crate) fn density(r: &Reader<'_>) -> Density {
    let row = desktop_row(r);
    let two_line = r.row_tall();
    let touch = r.min_hit_target().max(TOUCH_MIN);
    Density {
        desktop: Rows {
            bar: row,
            row,
            row_two_line: two_line.max(row),
            control: row,
            hit: row,
        },
        compact: Rows {
            bar: touch,
            row: touch,
            row_two_line: two_line.max(touch),
            control: touch,
            hit: touch,
        },
    }
}

// Why: Every surface draws the control radius on all four corners (native bar
// N5) unless NOTCHED_SURFACES turns the notch back on, when each takes the
// theme's shape, or the site card's notch for a theme without shapes. The
// brand mark always keeps its notch.
pub(crate) fn shapes(r: &Reader<'_>) -> Shapes {
    let notched = |step| {
        let (main, notch) = (r.radius(step), r.radius(RadiusStep::Xs));
        [main, notch, main, main]
    };
    let plain = [CONTROL_RADIUS; 4];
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
