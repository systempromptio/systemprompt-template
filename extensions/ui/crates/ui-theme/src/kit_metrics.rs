//! The Kit's control metrics, set from the space, radius, glyph and control
//! tokens.

use std::sync::OnceLock;

use rune_kit::{
    ButtonMetrics, BySize, CheckboxColors, DialogMetrics, FieldMetrics, IconButtonMetrics,
    KeybindMetrics, Kit, MenuMetrics, Metrics, PopupRowMetrics, ProgressMetrics, SegmentedMetrics,
    SelectMetrics, TextAreaMetrics,
};
use systemprompt_theme_decl::{ControlRole, ControlSize, GlyphStep, RadiusStep, Role, SpaceStep};

use crate::ext::Tokens;
use crate::fixed::{CONTROL_RADIUS, DESKTOP_ROW_MAX};
use crate::kit_groups::desktop_row;
use crate::reader::Reader;

// Why: Rune sizes controls in five steps and the declaration in three. A
// desktop control is a tool's height (native bar N9): regular is the desktop
// row, small one `space.xxs` under it unless the declared small step is
// smaller still, large never taller than the desktop row's ceiling, and the
// outer steps one `space.xxs` beyond. Every step draws the one control
// radius. A compact width raises its targets in the view, from
// `Tokens::density`.
fn by_size<T>(r: &Reader<'_>, at: impl Fn(f32, f32, f32, f32) -> T) -> BySize<T> {
    let gap = r.space(SpaceStep::Xxs);
    let regular = desktop_row(r);
    let small = r.control(ControlSize::Sm).min(regular - gap);
    let large = r.control(ControlSize::Md).min(DESKTOP_ROW_MAX).max(regular);
    let extra_large = r.control(ControlSize::Lg).min(large + gap);
    let (pad_sm, pad_md, pad_lg) = (
        r.space(SpaceStep::Sm),
        r.space(SpaceStep::Md),
        r.space(SpaceStep::Lg),
    );
    let (glyph_sm, glyph_md, glyph_lg) = (
        r.glyph(GlyphStep::Sm),
        r.glyph(GlyphStep::Md),
        r.glyph(GlyphStep::Lg),
    );
    BySize {
        mini: at(small - gap, pad_sm, CONTROL_RADIUS, glyph_sm),
        small: at(small, pad_sm, CONTROL_RADIUS, glyph_sm),
        regular: at(regular, pad_md, CONTROL_RADIUS, glyph_md),
        large: at(large, pad_md, CONTROL_RADIUS, glyph_md),
        extra_large: at(extra_large, pad_lg, CONTROL_RADIUS, glyph_lg),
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
            height: desktop_row(r),
            large_height: DESKTOP_ROW_MAX.max(desktop_row(r)),
            padding_x: r.space(SpaceStep::Xs),
            radius: CONTROL_RADIUS,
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
            height: desktop_row(r),
            padding_x: r.space(SpaceStep::Sm),
            radius: CONTROL_RADIUS,
            ..SegmentedMetrics::kit(kit)
        }),
        disclosure_header_height: Some(desktop_row(r)),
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
            height: desktop_row(r),
            radius: CONTROL_RADIUS,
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

// Why: a touch size class presses every control with a finger, so in these
// tokens each button, icon button and segment is at least the compact hit
// target (the theme's declared minimum floored at 44 points, every brand)
// and `hit_floor` holds it, in both dimensions, for a control the kit sizes
// by its content. Tokens already floored are their own touch variant.
impl Tokens {
    #[must_use]
    pub fn touch(&self) -> &Self {
        if self.hit_floor >= self.density.compact.hit {
            return self;
        }
        self.touch
            .0
            .get_or_init(|| Box::new(self.floored_for_touch()))
    }

    fn floored_for_touch(&self) -> Self {
        let floor = self.density.compact.hit;
        let mut t = self.clone();
        let m = &mut t.kit.metrics;
        let button = m.button.unwrap_or_else(|| ButtonMetrics::kit(&self.kit));
        m.button = Some(floored(button, |b| ButtonMetrics {
            height: b.height.max(floor),
            ..b
        }));
        let icon = m
            .icon_button
            .unwrap_or_else(|| IconButtonMetrics::kit(&self.kit));
        m.icon_button = Some(floored(icon, |b| IconButtonMetrics {
            size: b.size.max(floor),
            ..b
        }));
        let segmented = m
            .segmented
            .unwrap_or_else(|| SegmentedMetrics::kit(&self.kit));
        m.segmented = Some(SegmentedMetrics {
            height: segmented
                .height
                .max(floor + segmented.inset + segmented.inset),
            ..segmented
        });
        t.hit_floor = floor;
        t
    }
}

#[derive(Debug, Default)]
pub(crate) struct TouchVariant(OnceLock<Box<Tokens>>);

impl Clone for TouchVariant {
    fn clone(&self) -> Self {
        Self::default()
    }
}

fn floored<T: Copy>(steps: BySize<T>, at: impl Fn(T) -> T) -> BySize<T> {
    BySize {
        mini: at(steps.mini),
        small: at(steps.small),
        regular: at(steps.regular),
        large: at(steps.large),
        extra_large: at(steps.extra_large),
    }
}
