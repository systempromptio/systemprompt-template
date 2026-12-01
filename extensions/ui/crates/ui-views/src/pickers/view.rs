//! The picker overlay: a panel on the overlay elevation, fading in and out
//! (no travel, no scale), with focus held inside it while it is open and
//! handed back to its opener when it closes. At Regular and Wide it is
//! anchored to the control that opened it, inside the window, on the side
//! away from that control's context (below a search field), flipping when
//! it does not fit, with no scrim; opened with no control in view (the
//! palette) it is centred over a plain scrim. The model picker is that
//! centred Fluent dialog on Acrylic, with a head (its title and a close button), its
//! models grouped, and the detail column at Regular as at Wide. At
//! Compact it is a bottom sheet, edge to edge on the keyboard inset, with a
//! grabber and touch-sized rows: a drag down or Escape (system Back) closes
//! it. The search field drives it: typing filters at once, Up and Down move
//! the active row, Enter chooses. Its keys are the palette's and the
//! field's; none is drawn in the panel.

use std::rc::Rc;

use systemprompt_ui_components::layout::hairline;
use systemprompt_ui_components::motion;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::surface::{self, Elevation, Material, Notch};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{Align, El, Key, KeyEvent, Side, Tx, col, el, row};
use systemprompt_ui_components::theme::rune_kit::TextInput;
use systemprompt_ui_components::typography::TextRole;

use super::body::{self, DETAIL_EMS, PickerCtx, choose};
use super::head::head;
use super::row::{option_key, row_height};
use super::{
    PickerHost, PickerIntent, PickerItem, PickerKind, PickerList, PickerState, Ranked, ranked,
    sheet, strings,
};

// Why: the picker's scrim at half the overlay scrim's strength.
const SCRIM_SHARE: f32 = 0.5;

pub const PICKER_KEY: &str = "picker";
// Why: the panel's width in body-text ems, the command palette's measure;
// the model modal's list is narrower, since its detail column sits beside
// it and the two together stay near the palette's width.
const MEASURE: f32 = 46.0;
const MODEL_MEASURE: f32 = 30.0;

/// What a picker draws from besides its state: the list as the host has
/// it, the size class, the window's width, and the inset a Compact sheet
/// stands on (the keyboard, or the safe area when the keyboard is down).
pub struct PickerParts<'a> {
    pub list: &'a PickerList,
    pub size: SizeClass,
    pub width: f32,
    pub inset: f32,
}

// Why: focus goes back to the opener with a ring only when the keyboard
// is in use, so a pointer close leaves no ring at rest (N2).
pub(super) fn dismiss<S>(host: PickerHost<S>, state: &mut S, tx: &mut Tx) {
    let opener = (host.state)(state).close();
    (host.send)(state, PickerIntent::Close);
    if let Some(key) = opener {
        let ring = tx.focus_visible();
        tx.return_focus(key, ring);
    }
}

fn field<S: 'static>(ctx: &PickerCtx<S>, state: &PickerState, ids: Rc<Vec<String>>) -> El {
    let t = &ctx.t;
    let (host, key) = (ctx.host, ctx.key.clone());
    let lens = host.state;
    let input = TextInput::new(state.search())
        .plain()
        .leading_icon(t.kit.glyph.search)
        .width(None)
        .height(t.layout.space.xxl)
        .placeholder(strings::placeholder(ctx.kind))
        .label(strings::name(ctx.kind))
        .on_edit(move |s: &mut S| lens(s).search_mut())
        .on_change(move |s: &mut S, _| lens(s).set_active(0))
        .on_key(move |s: &mut S, ev: &KeyEvent, tx: &mut Tx| {
            let n = ids.len();
            match ev.key {
                Key::Escape => dismiss(host, s, tx),
                Key::Down | Key::Up if n > 0 => {
                    let p = lens(s);
                    p.step(n, if ev.key == Key::Down { 1 } else { -1 });
                    tx.scroll_into_view(option_key(&key, &ids[p.active()]));
                },
                Key::Enter => {
                    let chosen = ids.get(lens(s).active().min(n.saturating_sub(1))).cloned();
                    if let Some(id) = chosen.filter(|_| n > 0) {
                        choose(host, s, tx, &id);
                    }
                },
                _ => return false,
            }
            true
        })
        .build(&t.kit)
        .key(format!("{}-search", ctx.key));
    el().w_full().px(t.layout.space.xs).child(input)
}

fn row_ids(items: &[PickerItem], lines: &[Ranked]) -> Vec<String> {
    lines
        .iter()
        .filter_map(|l| match l {
            Ranked::Row { item, .. } => Some(items[*item].id.clone()),
            Ranked::Header(_) => None,
        })
        .collect()
}

fn active_item<'a>(
    items: &'a [PickerItem],
    lines: &[Ranked],
    active: usize,
) -> Option<&'a PickerItem> {
    lines
        .iter()
        .filter_map(|l| match l {
            Ranked::Row { item, .. } => Some(&items[*item]),
            Ranked::Header(_) => None,
        })
        .nth(active)
}

// Why: the side of its opener a picker opens on: below a search field at
// the top of the window, above the composer's chips at the bottom.
const fn side(kind: PickerKind) -> Side {
    match kind {
        PickerKind::Session | PickerKind::Project => Side::Bottom,
        _ => Side::Top,
    }
}

// Why: the model picker is a centred modal, not a popup on its chip: its
// list, tags and detail need more room than the composer's edge gives; the
// other anchored pickers hang from their recorded opener.
const fn anchor(kind: PickerKind, opener: Option<&str>) -> Option<&str> {
    match kind {
        PickerKind::Model => None,
        _ => opener,
    }
}

fn panel_width(t: &Tokens, parts: &PickerParts<'_>, kind: PickerKind, detail: bool) -> f32 {
    let s = &t.layout.space;
    if parts.size.is_compact() {
        return parts.width;
    }
    let room = (parts.width - s.md * 2.0).max(s.none);
    let measure = match kind {
        PickerKind::Model => MODEL_MEASURE,
        _ => MEASURE,
    };
    let base = TextRole::Body.style(t, parts.size).size
        * (measure + if detail { DETAIL_EMS } else { s.none });
    if room > s.none && room < base {
        room
    } else {
        base
    }
}

// Why: what leads the panel: the modal's head, a Compact sheet's
// grabber, or the plain overlay fill of an anchored popup.
fn skin<S: 'static>(ctx: &PickerCtx<S>, panel: El, modal: bool, travel: f32) -> El {
    let t = &*ctx.t;
    let host = ctx.host;
    if modal {
        return panel.child(head(ctx));
    }
    let panel = panel.fill(surface::fill(t, Elevation::Overlay));
    if !ctx.size.is_compact() {
        return panel;
    }
    let close = move |st: &mut S, open: bool, tx: &mut Tx| {
        if !open {
            dismiss(host, st, tx);
        }
    };
    let grab = sheet::grabber(t, &format!("{PICKER_KEY}-grabber"), ctx.size);
    panel.child(sheet::draggable(
        grab,
        host.state,
        PickerState::sheet_mut,
        travel,
        close,
    ))
}

// Why: the open picker's layer, a scrim and the panel, for the caller to
// put over the window; nothing when no picker is open.
pub fn picker<S: 'static>(
    t: &Tokens,
    state: &PickerState,
    parts: PickerParts<'_>,
    host: PickerHost<S>,
) -> Vec<El> {
    let Some(kind) = state.kind() else {
        return Vec::new();
    };
    let s = &t.layout.space;
    let size = parts.size;
    let compact = size.is_compact();
    let ctx = PickerCtx {
        t: Rc::new(t.clone()),
        key: PICKER_KEY.to_owned(),
        kind,
        size,
        host,
    };
    let (items, lines): (&[PickerItem], Vec<Ranked>) = match parts.list {
        PickerList::Ready(items) => (items, ranked(items, state.query())),
        _ => (&[], Vec::new()),
    };
    let ids = Rc::new(row_ids(items, &lines));
    let active = state.active().min(ids.len().saturating_sub(1));
    let current = active_item(items, &lines, active);
    let content = match parts.list {
        PickerList::Loading => body::loading(&ctx),
        PickerList::Ready(_) if ids.is_empty() => body::empty(&ctx, state.query()),
        PickerList::Ready(_) => body::list(&ctx, items, lines, active, state.query()),
        _ => body::problem(&ctx, parts.list),
    };
    // Why: the detail column stays while any row has facts, so moving the
    // active row never changes the panel's width and its placement.
    let modal = kind == PickerKind::Model && !compact;
    let detail =
        current.filter(|_| (modal || size.is_wide()) && items.iter().any(|i| !i.facts.is_empty()));
    let width = panel_width(t, &parts, kind, detail.is_some());
    let content = match detail {
        Some(item) => row()
            .w_full()
            .child(col().grow(1.0).shrink().min_w(s.none).child(content))
            .child(body::detail(t, item, size)),
        None => content,
    };
    let travel = row_height(t, size) * body::VISIBLE as f32;
    let mut panel = col()
        .key(format!("{PICKER_KEY}-panel"))
        .role("dialog")
        .label(strings::name(kind))
        .w(width)
        .max_w(width)
        .clip_rounded(t.material.overlay_radius);
    panel = skin(&ctx, panel, modal, travel);
    // Why: the panel fades as one; what it holds (the field, the rows as a
    // query filters them) lands at once inside it.
    panel = panel
        .child(motion::still(field(&ctx, state, ids)))
        .child(
            el().w_full()
                .h(hairline(t))
                .fill(t.kit.c.border_base)
                .a11y_hidden(),
        )
        .child(motion::still(content));
    // Why: Fluent's materials: a Compact sheet is the opaque overlay
    // surface; on a desktop the modal is a dialog and the anchored popup a
    // flyout, each frosted over what lies behind (surface::material).
    let panel = if compact {
        surface::shape(t, panel, Elevation::Overlay, Notch::Large)
    } else if modal {
        surface::material(t, panel, Material::Dialog)
    } else {
        surface::material(t, panel, Material::Flyout)
    };
    let panel = panel
        .modal_tx(true, move |st: &mut S, tx: &mut Tx| dismiss(host, st, tx));
    let scrim = el()
        .key(format!("{PICKER_KEY}-scrim"))
        .absolute(s.none, s.none)
        .w_full()
        .h_full()
        // Why: half the overlay scrim: the window behind stays legible, so the
        // panel's Acrylic has something to blur and reads as depth.
        .fill(t.kit.alpha(t.kit.c.scrim, t.kit.c.scrim.a * SCRIM_SHARE))
        .a11y_hidden();
    let layer = col()
        .key(format!("{PICKER_KEY}-layer"))
        .absolute(s.none, s.none)
        .w_full()
        .h_full();
    if compact {
        let panel = sheet::follow(t, panel, state.sheet(), travel);
        let layer = layer.justify_end().pb(parts.inset).child(panel);
        return vec![motion::overlay(t, scrim), motion::overlay(t, layer)];
    }
    let Some(opener) = anchor(kind, state.opener()) else {
        let layer = layer
            .padding(s.md)
            .align(Align::Center)
            .center()
            .child(panel);
        return vec![motion::overlay(t, scrim), motion::dialog(t, layer)];
    };
    // Why: a picker anchored to its opener is a popup, not a modal page:
    // no scrim dims the context it was opened from.
    let panel = panel.anchored_fit(opener.to_owned(), side(kind), Align::Start, s.xs);
    vec![motion::flyout(t, panel)]
}
