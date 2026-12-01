//! The toolbar's controls: the palette opener, the project switcher, and
//! the size and focus ring every bar control shares. The side toggles are
//! the working pane's (`work::sidebar_toggle`, `work::pane_toggle`).

use systemprompt_screens::frame::TitleBarModel;
use systemprompt_ui_components::button::ButtonSize;
use systemprompt_ui_components::icon_button::{IconButtonKind, IconButtonProps};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, icon, row, text};
use systemprompt_ui_components::typography::TextRole;

use super::{Dispatch, FrameIntent, SizeClass, hit_target, strings, tip};

pub(super) fn palette<S: 'static>(
    t: &Tokens,
    open: bool,
    size: SizeClass,
    send: Dispatch<S>,
) -> El {
    let button = IconButtonProps::new("open-palette", t.kit.glyph.search, strings::OPEN_PALETTE)
        .kind(IconButtonKind::Ghost)
        .size(control_size(size))
        .expanded(open)
        .view(t, move |state: &mut S| {
            send(state, FrameIntent::OpenPalette)
        });
    tip(
        sized(button, t, size),
        strings::OPEN_PALETTE,
        &FrameIntent::OpenPalette,
    )
}

pub(super) const fn control_size(size: SizeClass) -> ButtonSize {
    match size {
        SizeClass::Compact => ButtonSize::Large,
        SizeClass::Regular | SizeClass::Wide => ButtonSize::Small,
    }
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
    size: SizeClass,
    send: Dispatch<S>,
) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    let (name, label, ink) = match &model.project {
        Some(entry) => (entry.name.as_str(), strings::SWITCH_PROJECT, k.c.text_base),
        None => (strings::NO_PROJECT, strings::OPEN_PROJECT, k.c.text_muted),
    };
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
