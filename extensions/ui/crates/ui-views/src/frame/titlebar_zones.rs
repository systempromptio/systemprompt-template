//! The header row's three zones at Regular and Wide, each over its column.
//! Lead (over the sidebar): the window's own buttons' space, the sidebar's
//! toggle, the brand mark and the one app menu. Centre (over the
//! conversation): the project switcher, then the page's layer, the session
//! header or nothing. Trail (over the working pane): the pane's layer with
//! its Back, Forward and Close, then the palette opener, the status and
//! update control and the pane's toggle. A zone over a docked column takes
//! its width; over a closed one it shrinks to its controls.

use systemprompt_screens::frame::TitleBarModel;
use systemprompt_ui_components::surface::brand_mark;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, el, row};

use super::app_menu::{AppMenu, app_menu};
use super::layers::HeaderLayers;
use super::layers_view::layers;
use super::status::{retry, status_button};
use super::status_bar::{UpdateBar, slot};
use super::titlebar::TitleBarStatus;
use super::titlebar_controls::{palette, project};
use super::work::{ColumnDrag, Fit, Shown, Side, WorkIntent, pane_toggle, sidebar_toggle};
use super::{Dispatch, FrameIntent, SizeClass, header_strings as words, strings};

/// How wide each zone is drawn: `lead` and `centre` fixed where their
/// columns are docked, `trail` the pane's width where only it is known.
#[derive(Debug, Clone, Copy, Default)]
pub(super) struct ZoneWidths {
    pub lead: Option<f32>,
    pub centre: Option<f32>,
    pub trail: Option<f32>,
}

// Why: a held divider moves its column before the release raises its
// intent; the zones follow the width the columns draw now, and the
// conversation gives or takes the difference, as it does in the columns.
pub(super) fn live(fit: Fit, drag: &ColumnDrag) -> Fit {
    let held = |side: Side, shown: Shown| match (shown, drag.width(side)) {
        (Shown::Docked(_), Some(width)) => Shown::Docked(width),
        _ => shown,
    };
    let sidebar = held(Side::Sidebar, fit.sidebar);
    let pane = held(Side::Pane, fit.pane);
    let moved = fit.sidebar.taken() - sidebar.taken() + fit.pane.taken() - pane.taken();
    Fit {
        sidebar,
        pane,
        chat: fit.chat + moved,
    }
}

// Why: with both sides docked the centre takes the conversation's width and
// the trail the rest, so the trail starts at the pane's edge; with the
// sidebar closed the trail takes the pane's width less what the window's own
// buttons take at the trailing end, which the row leaves beside it.
pub(super) fn widths(fit: Option<Fit>, caption_trailing: f32) -> ZoneWidths {
    let Some(fit) = fit else {
        return ZoneWidths::default();
    };
    let docked = |side: Shown| matches!(side, Shown::Docked(_)).then(|| side.taken());
    let lead = docked(fit.sidebar);
    let pane = docked(fit.pane);
    ZoneWidths {
        lead,
        centre: lead.and(pane).map(|_| fit.chat),
        trail: pane
            .filter(|_| lead.is_none())
            .map(|w| (w - caption_trailing).max(0.0)),
    }
}

fn zone(t: &Tokens, key: &'static str, label: &'static str) -> El {
    row()
        .key(key)
        .role("group")
        .label(label)
        .h_full()
        .gap(t.layout.space.xs)
        .center_y()
        .window_drag()
}

pub(super) fn lead<S: 'static>(
    t: &Tokens,
    (model, status): (&TitleBarModel, &TitleBarStatus<'_>),
    menu: Option<&AppMenu<S>>,
    width: Option<f32>,
    size: SizeClass,
    send: Dispatch<S>,
    layer: &mut Vec<El>,
) -> El {
    let work = move |state: &mut S, intent: WorkIntent| send(state, FrameIntent::Work(intent));
    let mut lead = zone(t, "bar-lead", words::LEAD_ZONE)
        .child(
            el().key("window-controls")
                .role("group")
                .label(strings::WINDOW_CONTROLS)
                .w(status.window_controls)
                .a11y_hidden(),
        )
        .child(sidebar_toggle(t, model.sidebar_open, size, work))
        .child(brand_mark(t, "brand-mark", t.icons.md));
    if let Some(menu) = menu {
        lead = lead.child(app_menu(t, menu, size, send, layer));
    }
    match width {
        Some(w) => lead.min_w(w),
        None => lead,
    }
}

pub(super) fn centre<S: 'static>(
    t: &Tokens,
    (model, status): (&TitleBarModel, &TitleBarStatus<'_>),
    (page, header): (Option<HeaderLayers>, Option<El>),
    width: Option<f32>,
    size: SizeClass,
    send: Dispatch<S>,
) -> El {
    let s = &t.layout.space;
    let mut centre = zone(t, "bar-centre", words::CENTRE_ZONE)
        .shrink()
        .min_w(s.none);
    centre = match width {
        Some(w) => centre.w(w),
        None => centre.grow(1.0),
    };
    if let Some(open) = status.switcher {
        centre = centre.child(project(t, model, open, size, send));
    }
    let held = |inner: El| {
        row()
            .key("header-slot")
            .grow(1.0)
            .shrink()
            .min_w(s.none)
            .child(inner)
    };
    centre.child(match (page, header) {
        (Some(page), _) => held(layers(
            t,
            "page-layers",
            words::PAGE_LAYERS,
            page,
            size,
            send,
        )),
        (None, Some(header)) => held(header),
        (None, None) => col().key("spacer").grow(1.0),
    })
}

// Why: the status control is drawn on every size while signed in, sidebar
// open or closed; its Retry follows it off a phone.
pub(super) fn status_controls<S: 'static>(
    t: &Tokens,
    (model, status): (&TitleBarModel, &TitleBarStatus<'_>),
    update: Option<&UpdateBar<'_, S>>,
    size: SizeClass,
    send: Dispatch<S>,
    layer: &mut Vec<El>,
) -> Vec<El> {
    if !model.signed_in {
        return Vec::new();
    }
    let mut out = Vec::new();
    match (update, status.sync) {
        (Some(update), _) => out.push(slot(t, status, update, size, send, layer)),
        (None, Some(sync)) => out.push(status_button(t, sync, status.status_open, size, send)),
        (None, None) => {},
    }
    if let Some(sync) = status.sync.filter(|_| !size.is_compact()) {
        out.extend(retry(t, sync, status.key_review, size, send));
    }
    out
}

pub(super) fn trail<S: 'static>(
    t: &Tokens,
    (model, status): (&TitleBarModel, &TitleBarStatus<'_>),
    (pane, update): (Option<HeaderLayers>, Option<&UpdateBar<'_, S>>),
    widths: ZoneWidths,
    size: SizeClass,
    send: Dispatch<S>,
    layer: &mut Vec<El>,
) -> El {
    let s = &t.layout.space;
    let work = move |state: &mut S, intent: WorkIntent| send(state, FrameIntent::Work(intent));
    let mut trail = zone(t, "bar-trail", words::TRAIL_ZONE);
    trail = match (widths.centre, widths.trail) {
        (Some(_), _) => trail.grow(1.0).shrink().min_w(s.none),
        (None, Some(w)) => trail.min_w(w),
        (None, None) => trail,
    };
    if let Some(pane) = pane {
        trail = trail.child(layers(
            t,
            "pane-layers",
            words::PANE_LAYERS,
            pane,
            size,
            send,
        ));
    }
    trail = trail.child(col().key("trail-spacer").grow(1.0));
    if let Some(open) = status.palette {
        trail = trail.child(palette(t, open, size, send));
    }
    trail = trail.children(status_controls(
        t,
        (model, status),
        update,
        size,
        send,
        layer,
    ));
    if let Some(open) = status.pane {
        trail = trail.child(pane_toggle(t, open, size, work));
    }
    trail
}
