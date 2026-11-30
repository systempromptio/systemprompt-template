//! The bar across the top of the main column, on the app's ground: the
//! sidebar toggle while the sidebar is out of view, the project switcher
//! with its path, the details toggle, and the live sync line while the
//! sidebar (which carries it at its foot) is out of view. A failed sync
//! shows its cause: in the bar with a Retry on a regular width, in a
//! one-line banner under the bar on a compact one. [`account`] is the
//! sidebar foot's line: the instance chip and the same live sync state.

use std::f32::consts::FRAC_PI_2;

use systemprompt_harness::client::screen::frame::TitleBarModel;
use systemprompt_harness::client::screen::governance::{InstanceName, SyncLine};
use systemprompt_ui_components::button::ButtonSize;
use systemprompt_ui_components::icon_button::{IconButtonKind, IconButtonProps};
use systemprompt_ui_components::motion::pressable;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, el, icon, row, text};
use systemprompt_ui_components::theme::rune_kit::shell;

use super::status::{banner, retry, sync};
use super::{Dispatch, FrameIntent, SizeClass, strings};

/// What the title bar and the sidebar's account line show beside their
/// models: the active instance and its sync line (from the governance
/// model), the width the window's own controls take at the leading edge
/// (`Cx::titlebar_inset`), and whether the details panel is open (`None`
/// when the main area has none to show).
#[derive(Debug, Clone, Copy)]
pub struct TitleBarStatus<'a> {
    pub instance: Option<&'a InstanceName>,
    pub sync: SyncLine,
    pub window_controls: f32,
    pub inspector: Option<bool>,
}

pub fn titlebar<S: 'static>(
    t: &Tokens,
    model: &TitleBarModel,
    status: &TitleBarStatus<'_>,
    size: SizeClass,
    send: Dispatch<S>,
) -> El {
    let s = &t.layout.space;
    // Why: the sidebar carries the toggle and the sync line while it shows;
    // the bar takes them over when it does not, so neither is ever out of
    // reach.
    let hidden = size.is_compact() || !model.sidebar_open;
    let mut bar = row()
        .key("titlebar")
        .role("banner")
        .label(strings::TITLE_BAR)
        .w_full()
        .min_h(t.layout.row_tall.max(size.hit_target(t)))
        .px(s.xs)
        .gap(s.xs)
        .center_y();
    if hidden {
        bar = bar
            .child(
                el().key("window-controls")
                    .role("group")
                    .label(strings::WINDOW_CONTROLS)
                    .w(status.window_controls)
                    .a11y_hidden(),
            )
            .child(toggle(t, model.sidebar_open, size, send));
    }
    bar = bar
        .child(project(t, model, size, send))
        .child(col().key("spacer").grow(1.0));
    if !model.signed_in {
        bar = bar.child(
            text(strings::SIGNED_OUT)
                .key("signed-out")
                .font(t.kit.ty.small)
                .color(t.kit.c.text_muted),
        );
    } else if hidden {
        bar = bar.child(sync(t, status.sync, size));
        let button = (!size.is_compact())
            .then(|| retry(t, status.sync, size, send))
            .flatten();
        bar = bar.children(button);
    }
    if let Some(open) = status.inspector {
        bar = bar.child(details(t, open, size, send));
    }
    match (size.is_compact(), banner(t, status, send)) {
        (true, Some(banner)) => col()
            .key("titlebar-stack")
            .w_full()
            .child(bar)
            .child(banner),
        _ => bar,
    }
}

fn details<S: 'static>(t: &Tokens, open: bool, size: SizeClass, send: Dispatch<S>) -> El {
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
    sized(button, t, size).expanded(open)
}

pub(super) const fn control_size(size: SizeClass) -> ButtonSize {
    match size {
        SizeClass::Compact => ButtonSize::Large,
        SizeClass::Regular | SizeClass::Wide => ButtonSize::Small,
    }
}

pub(super) fn sized(e: El, t: &Tokens, size: SizeClass) -> El {
    let hit = size.hit_target(t);
    e.min_w(hit).min_h(hit)
}

fn toggle<S: 'static>(t: &Tokens, open: bool, size: SizeClass, send: Dispatch<S>) -> El {
    // Why: on a compact width the list is the root page, so with a session
    // open the leading control goes back to it rather than toggling a panel.
    if size.is_compact() && !open {
        let back = IconButtonProps::new(
            "toggle-sidebar",
            t.kit.glyph.chevron_down,
            strings::BACK_TO_SESSIONS,
        )
        .kind(IconButtonKind::Ghost)
        .size(control_size(size))
        .view(t, move |state: &mut S| {
            send(state, FrameIntent::ToggleSidebar)
        });
        return sized(back, t, size).rotate(FRAC_PI_2).expanded(false);
    }
    let label = if open {
        strings::HIDE_SIDEBAR
    } else {
        strings::SHOW_SIDEBAR
    };
    // Why: the open state is the element's, not the button's look: a ghost
    // button drawn expanded is a filled tile, which reads as pressed.
    let button = IconButtonProps::new("toggle-sidebar", &shell::SIDEBAR, label)
        .kind(IconButtonKind::Ghost)
        .size(control_size(size))
        .view(t, move |state: &mut S| {
            send(state, FrameIntent::ToggleSidebar)
        });
    sized(button, t, size).expanded(open)
}

fn project<S: 'static>(
    t: &Tokens,
    model: &TitleBarModel,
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
        .min_h(size.hit_target(t))
        .shrink()
        .min_w(s.none)
        .px(s.xs)
        .gap(s.xxs)
        .center_y()
        .radius(k.radius.md)
        .child(
            text(name.to_owned())
                .key("project-name")
                .font(k.ty.ui_medium)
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
        .focus_ring(s.xxs, s.none, k.c.border_focus)
        .on_press(move |state: &mut S| send(state, FrameIntent::OpenProjectSwitcher));
    let mut group = row()
        .key("project")
        .gap(s.xs)
        .center_y()
        .shrink()
        .min_w(s.none)
        .child(pressable(t, switcher));
    if let (Some(entry), false) = (&model.project, size.is_compact()) {
        group = group.child(
            text(entry.directory.display().to_string())
                .key("project-directory")
                .font(k.ty.small)
                .color(k.c.text_muted)
                .shrink()
                .min_w(s.none)
                .truncate_middle(),
        );
    }
    group
}
