//! The header row's status control with the desktop update beside the sync,
//! in the trail zone whether the sidebar is open or not: the sync dot while
//! the update is quiet; a small progress bar while it downloads; the accent
//! Update pill once it is ready (busy while it installs); the warning dot
//! when a step failed. A sync failure always wins. The control opens the
//! status flyout, anchored to it, in the window's layer; signed out, with no
//! sync line, the flyout anchors to an empty point where the control would
//! be.

use crate::frame::strings::FrameWords;
use crate::frame::update_strings::UpdateWords;
use systemprompt_screens::governance::SyncLine;
use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::indicators::{ProgressBar, StatusDot};
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::popover::Popover;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, el, row};

use super::status::status_button;
use super::titlebar::{BarExtras, compose, control_size, sized};
use super::update::{StatusMark, UpdateLine, UpdateView};
use super::{
    Dispatch, FrameIntent, SizeClass, TitleBarStatus, hit_target, strings, tip,
    update_strings as words,
};
use systemprompt_ui_screens::frame::TitleBarModel;

pub(crate) const FLYOUT_KEY: &str = "status-flyout";
const PILL_KEY: &str = "update-pill";
const SYNC_KEY: &str = "sync";
const ANCHOR_KEY: &str = "status-anchor";

/// The update as the bar carries it: what it shows, whether the status
/// flyout is open, how the host closes it, and whether motion is reduced.
#[derive(Debug)]
pub struct UpdateBar<'a, S> {
    pub view: &'a UpdateView,
    pub open: bool,
    pub close: fn(&mut S),
    pub reduced_motion: bool,
}

// Why: as [`titlebar_with`](super::titlebar_with), with the update beside
// the sync and the status flyout opening into `extras.layer`.
pub fn titlebar_updating<S: 'static>(
    t: &Tokens,
    (model, status): (&TitleBarModel, &TitleBarStatus<'_>),
    header: Option<El>,
    extras: BarExtras<'_, '_, S>,
    (size, send): (SizeClass, Dispatch<S>),
) -> El {
    compose(t, (model, status), header, extras, (size, send))
}

// Why: the words the control is named with and its tooltip says.
fn named(sync: Option<SyncLine>, view: &UpdateView, locale: Locale) -> String {
    match &view.line {
        UpdateLine::Downloading { version, .. } => {
            words::downloading_tip(locale, version, view.line.percent().unwrap_or_default())
        },
        UpdateLine::Ready { version } => words::ready(locale, version),
        UpdateLine::Installing { version } => words::installing(locale, version),
        UpdateLine::Failed(message) => message.clone(),
        _ => view
            .error
            .clone()
            .unwrap_or_else(|| sync.map_or_else(String::new, |line| strings::sync(locale, line))),
    }
}

fn pill<S: 'static>(
    t: &Tokens,
    (busy, name): (bool, &str),
    size: SizeClass,
    send: Dispatch<S>,
    locale: Locale,
) -> El {
    let button = ButtonProps::new(PILL_KEY, UpdateWords::Pill.text(locale))
        .kind(ButtonKind::Primary)
        .size(control_size(size))
        .busy(busy)
        .view(t, move |state: &mut S| send(state, FrameIntent::ShowStatus));
    tip(sized(button, t, size), name, &FrameIntent::ShowStatus)
}

// Why: the dot or the bar in a hit target of its own, named with the whole
// state, as the sync dot is.
fn marked<S: 'static>(
    t: &Tokens,
    key: &'static str,
    (mark, name): (El, &str),
    open: bool,
    (size, send, locale): (SizeClass, Dispatch<S>, Locale),
) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    let target = hit_target(t, size);
    let control = row()
        .key(key)
        .role("button")
        .label(name.to_owned())
        .description(FrameWords::StatusOpen.text(locale))
        .expanded(open)
        .focusable(true)
        .min_w(target)
        .min_h(target)
        .center()
        .radius(t.layout.control_radius)
        .on_press(move |state: &mut S| send(state, FrameIntent::ShowStatus))
        .child(mark.a11y_hidden());
    let control = k
        .interactive(control)
        .focus_ring(s.xxs, -s.xxs, k.c.border_focus);
    tip(control, name, &FrameIntent::ShowStatus)
}

fn mark_control<S: 'static>(
    t: &Tokens,
    key: &'static str,
    sync: Option<SyncLine>,
    bar: &UpdateBar<'_, S>,
    (size, send, locale): (SizeClass, Dispatch<S>, Locale),
) -> El {
    let name = named(sync, bar.view, locale);
    match StatusMark::of(sync, bar.view) {
        StatusMark::Pill { busy } => pill(t, (busy, &name), size, send, locale),
        StatusMark::Progress { fraction, .. } => {
            let s = &t.layout.space;
            let width = hit_target(t, size) - s.xs - s.xs;
            let progress = ProgressBar::new("update-progress")
                .fraction(fraction)
                .label(name.clone())
                .build(t)
                .w(width);
            marked(t, key, (progress, &name), bar.open, (size, send, locale))
        },
        StatusMark::Dot(tone) => {
            let dot = StatusDot::new("update-dot", tone, name.clone()).build(t);
            marked(t, key, (dot, &name), bar.open, (size, send, locale))
        },
    }
}

// Why: the control the flyout hangs from: the update's mark while it is
// urgent, else the sync dot, else an empty point at the same place.
pub(super) fn slot<S: 'static>(
    t: &Tokens,
    status: &TitleBarStatus<'_>,
    bar: &UpdateBar<'_, S>,
    (size, send): (SizeClass, Dispatch<S>),
    layer: &mut Vec<El>,
) -> El {
    let locale = status.locale;
    let urgent = StatusMark::urgent(status.sync, bar.view);
    let trigger = match (urgent, status.sync) {
        (true, _) => mark_control(t, SYNC_KEY, status.sync, bar, (size, send, locale)),
        (false, Some(sync)) => status_button(t, sync, bar.open, (size, send), locale),
        (false, None) => el().key(ANCHOR_KEY).a11y_hidden(),
    };
    let mut flyout = Popover::new(FLYOUT_KEY, trigger)
        .label(UpdateWords::Flyout.text(locale))
        .open(bar.open)
        .on_close(bar.close);
    if bar.open {
        flyout = flyout.child(super::status_flyout::body(t, status, bar, size, send));
    }
    flyout.build(t, layer)
}
