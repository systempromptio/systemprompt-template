//! The Kit's control metrics, set from the space, radius, glyph and control
//! tokens.

use rune_kit::{
    ButtonMetrics, BySize, CheckboxColors, DialogMetrics, FieldMetrics, IconButtonMetrics,
    KeybindMetrics, Kit, MenuMetrics, Metrics, PopupRowMetrics, ProgressMetrics,
    SegmentedMetrics, SelectMetrics, TextAreaMetrics,
};
use systemprompt_theme::{ControlRole, ControlSize, GlyphStep, RadiusStep, Role, SpaceStep};

use crate::reader::Reader;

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

pub(crate) fn metrics(r: &Reader<'_>, kit: &Kit) -> Metrics {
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

