//! The toolbar's controls: the palette opener, the details and sidebar
//! toggles, the project switcher, and the size and focus ring every bar
//! control shares.

use systemprompt_screens::frame::TitleBarModel;
use systemprompt_ui_components::button::ButtonSize;
use systemprompt_ui_components::icon_button::{IconButtonKind, IconButtonProps};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, icon, row, text};
use systemprompt_ui_components::theme::rune_kit::{glyphs as kit_glyphs, shell};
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

pub(super) fn details<S: 'static>(
    t: &Tokens,
    open: bool,
    size: SizeClass,
    send: Dispatch<S>,
) -> El {
    let label = if open {
        strings::HIDE_DETAILS
    } else {
        strings::SHOW_DETAILS
    };
    let button = IconButtonProps::new("toggle-inspector", &shell::INSPECTOR, label)
        .kind(IconButtonKind::Ghost)
        .size(control_size(size))
        .view(t, move |state: &mut S| {
            send(state, FrameIntent::ToggleInspector)
        });
    tip(
        sized(button, t, size).expanded(open),
        label,
        &FrameIntent::ToggleInspector,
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

// Why: the bar's leading control is always the sidebar toggle, at Compact
// too, where it opens the drawer: the main column is the root page there,
// and only a pushed page (the details) leads with a way back.
const TOGGLE_KEY: &str = "toggle-sidebar";

pub(super) fn toggle<S: 'static>(t: &Tokens, open: bool, size: SizeClass, send: Dispatch<S>) -> El {
    let label = if open {
        strings::HIDE_SIDEBAR
    } else {
        strings::SHOW_SIDEBAR
    };
    // Why: the open state is the element's, not the button's look: a ghost
    // button drawn expanded is a filled tile, which reads as pressed.
    let button = IconButtonProps::new(TOGGLE_KEY, &shell::SIDEBAR, label)
        .kind(IconButtonKind::Ghost)
        .size(control_size(size))
        .view(t, move |state: &mut S| {
            send(state, FrameIntent::ToggleSidebar)
        })
        .on_press_tx(move |state: &mut S, tx| {
            send(state, FrameIntent::ToggleSidebar);
            // Why: the toggle is drawn at the brand slot's end while the
            // sidebar shows and at the bar's leading edge while it does not,
            // so a press remounts it; focus follows it to where it lands.
            let ring = tx.focus_visible();
            tx.focus_when_shown(TOGGLE_KEY, ring);
        });
    tip(
        sized(button, t, size).expanded(open),
        label,
        &FrameIntent::ToggleSidebar,
    )
}

// Why: on the tab strip, whose tabs already carry the project's letter,
// the switcher is an icon with its name as its label and tooltip.
pub(super) fn project_button<S: 'static>(
    t: &Tokens,
    open: bool,
    size: SizeClass,
    send: Dispatch<S>,
) -> El {
    let button = IconButtonProps::new(
        "project-switcher",
        &kit_glyphs::FOLDER,
        strings::SWITCH_PROJECT,
    )
    .kind(IconButtonKind::Ghost)
    .size(control_size(size))
    .expanded(open)
    .view(t, move |state: &mut S| {
        send(state, FrameIntent::OpenProjectSwitcher)
    });
    tip(
        sized(button, t, size),
        strings::SWITCH_PROJECT,
        &FrameIntent::OpenProjectSwitcher,
    )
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
