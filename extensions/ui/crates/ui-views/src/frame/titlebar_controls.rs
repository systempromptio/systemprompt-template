//! The toolbar's controls: the palette opener, the project switcher, and
//! the size and focus ring every bar control shares. The side toggles are
//! the working pane's (`work::sidebar_toggle`, `work::pane_toggle`).

use crate::frame::strings::FrameWords;
use systemprompt_screens::frame::TitleBarModel;
use systemprompt_ui_components::button::ButtonSize;
use systemprompt_ui_components::icon_button::{IconButtonKind, IconButtonProps};
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, icon, row, text};
use systemprompt_ui_components::theme::rune_kit::{ControlSize, IconButtonMetrics};
use systemprompt_ui_components::typography::TextRole;

use super::{Dispatch, FrameIntent, SizeClass, hit_target, tip};

pub(super) fn palette<S: 'static>(
    t: &Tokens,
    open: bool,
    (size, locale): (SizeClass, Locale),
    send: Dispatch<S>,
) -> El {
    let button = IconButtonProps::new(
        "open-palette",
        t.kit.glyph.search,
        FrameWords::OpenPalette.text(locale),
    )
    .kind(IconButtonKind::Ghost)
    .size(control_size(size))
    .expanded(open)
    .view(t, move |state: &mut S| {
        send(state, FrameIntent::OpenPalette);
    });
    tip(
        sized(button, t, size),
        FrameWords::OpenPalette.text(locale),
        &FrameIntent::OpenPalette,
    )
}

pub(super) const fn control_size(size: SizeClass) -> ButtonSize {
    match size {
        SizeClass::Compact => ButtonSize::Large,
        SizeClass::Regular | SizeClass::Wide => ButtonSize::Small,
    }
}

// Why: what a sized control is wide: the touch target, or the kit's icon
// button square when that is wider.
pub(super) fn control_width(t: &Tokens, size: SizeClass) -> f32 {
    let control = match control_size(size) {
        ButtonSize::Small => ControlSize::Small,
        ButtonSize::Medium => ControlSize::Regular,
        ButtonSize::Large => ControlSize::Large,
    };
    let side = t.kit.metrics.icon_button.as_ref().map_or_else(
        || IconButtonMetrics::kit(&t.kit).get(control).size,
        |m| m.get(control).size,
    );
    hit_target(t, size).max(side)
}

// Why: the ring is drawn inside the control, so a control at the window's
// edge or in a clipped row keeps its whole ring (N6, N8).
pub(super) fn sized(e: El, t: &Tokens, size: SizeClass) -> El {
    let hit = hit_target(t, size);
    let ring = t.layout.space.xxs;
    e.min_w(hit)
        .min_h(hit)
        .focus_ring(ring, -ring, t.kit.c.border_focus)
}

pub(super) fn project<S: 'static>(
    t: &Tokens,
    model: &TitleBarModel,
    open: bool,
    (size, locale): (SizeClass, Locale),
    send: Dispatch<S>,
) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    let (name, label, ink) = model.project.as_ref().map_or_else(
        || {
            (
                FrameWords::NoProject.text(locale),
                FrameWords::OpenProject.text(locale),
                k.c.text_muted,
            )
        },
        |entry| {
            (
                entry.name.as_str(),
                FrameWords::SwitchProject.text(locale),
                k.c.text_base,
            )
        },
    );
    let switcher = row()
        .key("project-switcher")
        .role("button")
        .label(name)
        .description(label)
        .expanded(open)
        .min_h(hit_target(t, size))
        .shrink()
        .min_w(s.none)
        .px(s.xs)
        .gap(s.xxs)
        .center_y()
        .radius(t.layout.control_radius)
        .child(
            text(name.to_owned())
                .key("project-name")
                .font(TextRole::Body.style(t, size))
                .color(ink)
                .shrink()
                .min_w(s.none)
                .truncate()
                .a11y_hidden(),
        )
        .child(
            icon(k.glyph.chevron_down, t.icons.sm)
                .color(k.c.icon_muted)
                .a11y_hidden(),
        );
    let switcher = k
        .interactive(switcher.focusable(true))
        .focus_ring(s.xxs, -s.xxs, k.c.border_focus)
        .on_press(move |state: &mut S| send(state, FrameIntent::OpenProjectSwitcher));
    row()
        .key("project")
        .gap(s.xs)
        .center_y()
        .shrink()
        .min_w(s.none)
        .child(tip(switcher, label, &FrameIntent::OpenProjectSwitcher))
}
