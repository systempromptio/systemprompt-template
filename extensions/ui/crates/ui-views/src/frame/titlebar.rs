//! The title bar: the window controls' space, the sidebar toggle, the project
//! switcher, and the instance with its sync state.

use systemprompt_harness::client::screen::frame::TitleBarModel;
use systemprompt_harness::client::screen::governance::{Fix, InstanceName, SyncLine, fix};
use systemprompt_ui_components::button::{ButtonKind, ButtonProps, ButtonSize};
use systemprompt_ui_components::feedback::Tone;
use systemprompt_ui_components::icon_button::{IconButtonKind, IconButtonProps};
use systemprompt_ui_components::indicators::StatusDot;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, el, row, text};
use systemprompt_ui_components::theme::rune_kit::{RollingText, shell};

use super::size::SizeClass;
use super::{Dispatch, FrameIntent, strings};

/// What the title bar shows beside its model: the active instance and its
/// sync line (from the governance model), and the width the window's own
/// controls take at the leading edge (`Cx::titlebar_inset`).
#[derive(Debug, Clone, Copy)]
pub struct TitleBarStatus<'a> {
    pub instance: Option<&'a InstanceName>,
    pub sync: SyncLine,
    pub window_controls: f32,
}

pub fn titlebar<S: 'static>(
    t: &Tokens,
    model: &TitleBarModel,
    status: &TitleBarStatus<'_>,
    size: SizeClass,
    send: Dispatch<S>,
) -> El {
    let s = &t.layout.space;
    let mut bar = row()
        .key("titlebar")
        .role("banner")
        .label(strings::TITLE_BAR)
        .w_full()
        .min_h(t.layout.row_tall.max(size.hit_target(t)))
        .px(s.sm)
        .gap(s.sm)
        .center_y()
        .fill(t.kit.c.page)
        .child(
            el().key("window-controls")
                .role("group")
                .label(strings::WINDOW_CONTROLS)
                .w(status.window_controls)
                .a11y_hidden(),
        )
        .child(toggle(t, model.sidebar_open, size, send))
        .child(project(t, model, size, send))
        .child(col().key("spacer").grow(1.0));
    if model.signed_in {
        bar = bar.child(instance(t, status, size, send));
    } else {
        bar = bar.child(
            text(strings::SIGNED_OUT)
                .key("signed-out")
                .font(t.kit.ty.small)
                .color(t.kit.c.text_muted),
        );
    }
    bar
}

fn sized(e: El, t: &Tokens, size: SizeClass) -> El {
    let hit = size.hit_target(t);
    e.min_w(hit).min_h(hit)
}

const fn control_size(size: SizeClass) -> ButtonSize {
    match size {
        SizeClass::Regular => ButtonSize::Small,
        SizeClass::Compact => ButtonSize::Large,
    }
}

fn toggle<S: 'static>(t: &Tokens, open: bool, size: SizeClass, send: Dispatch<S>) -> El {
    let label = if open {
        strings::HIDE_SIDEBAR
    } else {
        strings::SHOW_SIDEBAR
    };
    let button = IconButtonProps::new("toggle-sidebar", &shell::SIDEBAR, label)
        .kind(IconButtonKind::Ghost)
        .size(control_size(size))
        .expanded(open)
        .view(t, move |state: &mut S| {
            send(state, FrameIntent::ToggleSidebar)
        });
    sized(button, t, size)
}

fn project<S: 'static>(
    t: &Tokens,
    model: &TitleBarModel,
    size: SizeClass,
    send: Dispatch<S>,
) -> El {
    let s = &t.layout.space;
    let (name, label) = match &model.project {
        Some(entry) => (entry.name.as_str(), strings::SWITCH_PROJECT),
        None => (strings::NO_PROJECT, strings::OPEN_PROJECT),
    };
    let button = ButtonProps::new("project-switcher", name)
        .kind(ButtonKind::Ghost)
        .size(control_size(size))
        .view(t, move |state: &mut S| {
            send(state, FrameIntent::OpenProjectSwitcher);
        })
        .description(label);
    let mut group = row()
        .key("project")
        .gap(s.xs)
        .center_y()
        .shrink()
        .min_w(s.none)
        .child(sized(button, t, size));
    if let (Some(entry), SizeClass::Regular) = (&model.project, size) {
        group = group.child(
            text(entry.directory.display().to_string())
                .key("project-directory")
                .font(t.kit.ty.small)
                .color(t.kit.c.text_muted)
                .shrink()
                .min_w(s.none)
                .truncate_middle(),
        );
    }
    group
}

fn tone(line: SyncLine) -> Tone {
    match line {
        SyncLine::Synced { .. } => Tone::Success,
        SyncLine::Syncing | SyncLine::Waiting => Tone::Info,
        SyncLine::Failed { .. } => Tone::Danger,
        SyncLine::SignedOut | SyncLine::Inactive | SyncLine::NoSync => Tone::Neutral,
    }
}

fn instance<S: 'static>(
    t: &Tokens,
    status: &TitleBarStatus<'_>,
    size: SizeClass,
    send: Dispatch<S>,
) -> El {
    let s = &t.layout.space;
    let line = status.sync;
    let words = strings::sync(line);
    // Why: the dot, the line and the retry change colour on the control
    // token, so a sync that starts, lands or fails crossfades in place.
    let mut sync = row()
        .key("sync")
        .role("status")
        .label(words.clone())
        .gap(s.xs)
        .center_y()
        .shrink()
        .min_w(s.none)
        .motion(t.motion.control)
        .child(
            StatusDot::new("sync-dot", tone(line), words.clone())
                .pulse(line.live())
                .build(t)
                .a11y_hidden(),
        );
    if size == SizeClass::Regular {
        sync = sync.child(
            RollingText::new("sync-line", words)
                .font(t.kit.ty.small)
                .color(t.kit.c.text_muted)
                .spring(t.motion.control)
                .build(&t.kit)
                .a11y_hidden(),
        );
    }
    let mut group = row()
        .key("instance")
        .gap(s.sm)
        .center_y()
        .shrink()
        .min_w(s.none);
    if let (Some(name), SizeClass::Regular) = (status.instance, size) {
        let name = strings::instance(name);
        let button = ButtonProps::new("instance-name", name)
            .kind(ButtonKind::Ghost)
            .size(control_size(size))
            .view(t, move |state: &mut S| {
                send(state, FrameIntent::OpenInstance)
            })
            .description(strings::INSTANCE);
        group = group.child(sized(button, t, size));
    }
    group = group.child(sync);
    if let Some(kind) = line.failure() {
        // Why: waiting out a rate limit or an outage is a retry the person
        // can ask for now.
        let remedy = match fix(kind) {
            Fix::Wait => Fix::SyncNow,
            other => other,
        };
        let retry = ButtonProps::new("sync-fix", strings::fix(remedy))
            .kind(ButtonKind::Secondary)
            .size(control_size(size))
            .view(t, move |state: &mut S| {
                send(state, FrameIntent::FixSync(remedy))
            });
        group = group.child(sized(retry, t, size));
    }
    group
}
