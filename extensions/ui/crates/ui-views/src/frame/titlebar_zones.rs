//! The header row's three zones at Regular and Wide, each over its column.
//! Lead (over the sidebar): the window's own buttons' space, the sidebar's
//! toggle, the brand mark and the one app menu. Centre (over the
//! conversation): the project switcher, then the page's layer, the session
//! header or nothing. Trail (over the working pane): the pane's layer with
//! its Back, Forward and Close, then the palette opener, the status and
//! update control and the pane's toggle. A zone over a docked column takes
//! its width; over a closed one it shrinks to its controls.

use crate::frame::nav_strings::NavWords;
use crate::frame::strings::FrameWords;
use systemprompt_ui_components::locale::Catalogue;
use systemprompt_ui_components::surface::brand_mark;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, el, row};
use systemprompt_ui_screens::frame::TitleBarModel;

use super::app_menu::{AppMenu, app_menu};
use super::layers::HeaderLayers;
use super::layers_view::{LayerFit, PANE_LAYERS_KEY, layers, tabs_width};
use super::status::{retry, status_button};
use super::status_bar::{UpdateBar, slot};
use super::titlebar::TitleBarStatus;
use super::titlebar_controls::{palette, project};
use super::work::{ColumnDrag, Fit, Shown, Side, WorkIntent, pane_toggle_in, sidebar_toggle_in};
use super::{Dispatch, FrameIntent, SizeClass, hit_target};

#[derive(Debug, Clone, Copy, Default)]
pub(super) struct ZoneWidths {
    pub lead: Option<f32>,
    pub centre: Option<f32>,
    pub trail: Option<f32>,
    pub pane: Option<f32>,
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
    let room = pane.map(|w| (w - caption_trailing).max(0.0));
    ZoneWidths {
        lead,
        centre: lead.and(pane).map(|_| fit.chat),
        trail: room.filter(|_| lead.is_none()),
        pane: room,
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
    (menu, width): (Option<&AppMenu<S>>, Option<f32>),
    (size, send): (SizeClass, Dispatch<S>),
    layer: &mut Vec<El>,
) -> El {
    let work = move |state: &mut S, intent: WorkIntent| send(state, FrameIntent::Work(intent));
    let locale = status.locale;
    let mut lead = zone(t, "bar-lead", NavWords::LeadZone.text(locale))
        .child(
            el().key("window-controls")
                .role("group")
                .label(FrameWords::WindowControls.text(locale))
                .w(status.window_controls)
                .a11y_hidden(),
        )
        .child(sidebar_toggle_in(
            t,
            model.sidebar_open,
            (size, locale),
            work,
        ))
        .child(brand_mark(t, "brand-mark", t.icons.md));
    if let Some(menu) = menu {
        lead = lead.child(app_menu(t, menu, (size, send, locale), layer));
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
    (size, send): (SizeClass, Dispatch<S>),
) -> El {
    let s = &t.layout.space;
    let locale = status.locale;
    let mut centre = zone(t, "bar-centre", NavWords::CentreZone.text(locale))
        .shrink()
        .min_w(s.none);
    centre = match width {
        Some(w) => centre.w(w),
        None => centre.grow(1.0),
    };
    if let Some(open) = status.switcher {
        centre = centre.child(project(t, model, open, (size, locale), send));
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
            ("page-layers", NavWords::PageLayers.text(locale)),
            page,
            LayerFit::PAGE,
            (size, send),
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
    (size, send): (SizeClass, Dispatch<S>),
    layer: &mut Vec<El>,
) -> Vec<El> {
    if !model.signed_in {
        return Vec::new();
    }
    let mut out = Vec::new();
    match (update, status.sync) {
        (Some(update), _) => out.push(slot(t, status, update, (size, send), layer)),
        (None, Some(sync)) => out.push(status_button(
            t,
            sync,
            status.status_open,
            (size, send),
            status.locale,
        )),
        (None, None) => {},
    }
    if let Some(sync) = status.sync.filter(|_| !size.is_compact()) {
        out.extend(retry(
            t,
            sync,
            status.key_review,
            (size, send),
            status.locale,
        ));
    }
    out
}

// Why: the centre keeps room for about this many hit targets (the project
// chip, the session title and its menu) before the trail may use the rest.
const CENTRE_KEEPS: f32 = 10.0;

// Why: the pane's tabs come first in the trail: every admitted tab is
// drawn whole with its label while the zone has room, then only the
// selected tab keeps its words, then none, glyph alone with its name in its
// tooltip; Back and Forward lead them only when they fit beside. `fixed`
// counts the zone's own controls after the layer (search, status, the pane
// toggle).
fn pane_fit(
    t: &Tokens,
    pane: &HeaderLayers,
    (fixed, room, centre): (usize, Option<f32>, Option<f32>),
    size: SizeClass,
) -> LayerFit {
    let Some(room) = room else {
        return LayerFit::ROOMY;
    };
    let s = &t.layout.space;
    let hit = hit_target(t, size);
    // Why: the trail reaches over the centre's free space, so what the
    // centre does not need for its project chip, title and session menu is
    // the pane layer's too.
    let spare = centre.map_or(s.none, |c| hit.mul_add(-CENTRE_KEEPS, c).max(s.none));
    let room = room + spare;
    let controls: f32 = (0..pane.trail.len() + fixed).map(|_| hit + s.xs).sum();
    let history: f32 = pane.lead.iter().map(|_| hit + s.xxs).sum();
    let room = room - s.xs;
    let need = |fit: LayerFit| {
        let lead = if fit.history { history } else { s.none };
        tabs_width(t, &pane.tabs, fit, size) + controls + lead
    };
    let fit = |history, label_selected| LayerFit {
        history,
        label_selected,
        label_all: false,
    };
    let tight = fit(false, false);
    [
        LayerFit::ROOMY,
        fit(true, true),
        fit(true, false),
        fit(false, true),
    ]
    .into_iter()
    .find(|fit| need(*fit) <= room)
    .unwrap_or(tight)
}

// Why: the trail zone keeps its controls' whole width: where the pane is
// narrower than they need, the zone reaches left over the centre's free
// space (the centre shrinks, the trail never does), so no tab is cut or
// drawn under Close, search, the status or the pane toggle.
pub(super) fn trail<S: 'static>(
    t: &Tokens,
    (model, status): (&TitleBarModel, &TitleBarStatus<'_>),
    (pane, update, widths): (Option<HeaderLayers>, Option<&UpdateBar<'_, S>>, ZoneWidths),
    (size, send): (SizeClass, Dispatch<S>),
    layer: &mut Vec<El>,
) -> El {
    let work = move |state: &mut S, intent: WorkIntent| send(state, FrameIntent::Work(intent));
    let locale = status.locale;
    let mut trail = zone(t, "bar-trail", NavWords::TrailZone.text(locale));
    trail = match (widths.centre, widths.trail) {
        (Some(_), _) => trail.grow(1.0),
        (None, Some(w)) => trail.min_w(w),
        (None, None) => trail,
    };
    let controls = status_controls(t, (model, status), update, (size, send), layer);
    let fixed =
        controls.len() + usize::from(status.palette.is_some()) + usize::from(status.pane.is_some());
    if let Some(pane) = pane {
        let fit = pane_fit(t, &pane, (fixed, widths.pane, widths.centre), size);
        trail = trail.child(layers(
            t,
            (PANE_LAYERS_KEY, NavWords::PaneLayers.text(locale)),
            pane,
            fit,
            (size, send),
        ));
    }
    trail = trail.child(col().key("trail-spacer").grow(1.0));
    if let Some(open) = status.palette {
        trail = trail.child(palette(t, open, (size, locale), send));
    }
    trail = trail.children(controls);
    if let Some(open) = status.pane {
        trail = trail.child(pane_toggle_in(t, open, (size, locale), work));
    }
    trail
}
