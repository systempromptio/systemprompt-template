//! The picker overlay: the command palette's panel over a frosted scrim,
//! entering and leaving on the overlay token, with focus held inside it
//! while it is open and handed back to its opener when it closes. At Regular
//! and Wide it opens beside the control that opened it (above the composer's
//! chip, below a search field), flipping when it does not fit; opened with
//! no control in view it is centred. At Compact it is a bottom sheet, edge to
//! edge on the keyboard inset, with a grabber and touch-sized rows: a drag
//! down or Escape (system Back) closes it. The search field drives it:
//! typing filters at once, Up and Down move the active row, Enter chooses.

use std::rc::Rc;

use systemprompt_ui_components::layout::hairline;
use systemprompt_ui_components::motion;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::surface::{self, Elevation, Notch};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{
    Align, El, Key, KeyEvent, Side, Transition, Tx, Vec2, col, el, row,
};
use systemprompt_ui_components::theme::rune_kit::TextInput;
use systemprompt_ui_components::typography::TextRole;

use super::body::{self, DETAIL_EMS, PickerCtx, choose};
use super::row::{option_key, row_height};
use super::{
    PickerHost, PickerIntent, PickerItem, PickerKind, PickerList, PickerState, Ranked, ranked,
    sheet, strings,
};

pub const PICKER_KEY: &str = "picker";
// Why: the panel's width in body-text ems, the command palette's measure.
const MEASURE: f32 = 46.0;

/// What a picker draws from besides its state: the list as the host has
/// it, the size class, the window's width, and the inset a Compact sheet
/// stands on (the keyboard, or the safe area when the keyboard is down).
pub struct PickerParts<'a> {
    pub list: &'a PickerList,
    pub size: SizeClass,
    pub width: f32,
    pub inset: f32,
}

fn dismiss<S>(host: PickerHost<S>, state: &mut S, tx: &mut Tx) {
    let opener = (host.state)(state).close();
    (host.send)(state, PickerIntent::Close);
    if let Some(key) = opener {
        tx.return_focus(key, true);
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

fn footer(t: &Tokens, size: SizeClass) -> El {
    let s = &t.layout.space;
    let keys: &[(&str, &str)] = &[
        ("Enter", strings::RUN),
        ("Up+Down", strings::MOVE),
        ("Escape", strings::CLOSE),
    ];
    row()
        .key(format!("{PICKER_KEY}-footer"))
        .w_full()
        .px(s.md)
        .py(s.xs)
        .border_sides([hairline(t), s.none, s.none, s.none], t.kit.c.border_base)
        .child(sheet::hints(t, size, "picker-hints", keys))
}

fn panel_width(t: &Tokens, parts: &PickerParts<'_>, detail: bool) -> f32 {
    let s = &t.layout.space;
    if parts.size.is_compact() {
        return parts.width;
    }
    let room = (parts.width - s.md * 2.0).max(s.none);
    let base = TextRole::Body.style(t, parts.size).size
        * (MEASURE + if detail { DETAIL_EMS } else { s.none });
    if room > s.none && room < base {
        room
    } else {
        base
    }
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
    let listed = !ids.is_empty();
    let active = state.active().min(ids.len().saturating_sub(1));
    let current = active_item(items, &lines, active);
    let content = match parts.list {
        PickerList::Loading => body::loading(&ctx),
        PickerList::Ready(_) if ids.is_empty() => body::empty(&ctx, state.query()),
        PickerList::Ready(_) => body::list(&ctx, items, lines, active, state.query()),
        _ => body::problem(&ctx, parts.list),
    };
    let detail = current.filter(|i| size.is_wide() && !i.facts.is_empty());
    let width = panel_width(t, &parts, detail.is_some());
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
        .shrink()
        .fill(surface::fill(t, Elevation::Overlay))
        .clip_rounded(t.kit.radius.lg);
    if compact {
        let close = move |st: &mut S, open: bool, tx: &mut Tx| {
            if !open {
                dismiss(host, st, tx);
            }
        };
        let grab = sheet::grabber(t, &format!("{PICKER_KEY}-grabber"), size);
        let lens = host.state;
        panel = panel.child(sheet::draggable(
            grab,
            lens,
            PickerState::sheet_mut,
            travel,
            close,
        ));
    }
    panel = panel
        .child(field(&ctx, state, ids))
        .child(
            el().w_full()
                .h(hairline(t))
                .fill(t.kit.c.border_base)
                .a11y_hidden(),
        )
        .child(content);
    if !compact && listed {
        panel = panel.child(footer(t, size));
    }
    let panel = surface::shape(t, panel, Elevation::Overlay, Notch::Large)
        .modal_tx(true, move |st: &mut S, tx: &mut Tx| dismiss(host, st, tx));
    let scrim = el()
        .key(format!("{PICKER_KEY}-scrim"))
        .absolute(s.none, s.none)
        .w_full()
        .h_full()
        .fill(t.kit.c.scrim)
        .a11y_hidden();
    let layer = col()
        .key(format!("{PICKER_KEY}-layer"))
        .absolute(s.none, s.none)
        .w_full()
        .h_full();
    let scrim = motion::backdrop(t, motion::frost(t, scrim));
    if compact {
        // Why: the sheet rises from the bottom edge on the overlay token and
        // follows a drag; Rune drops the travel under reduced motion.
        let spring = t.motion.overlay;
        let panel = sheet::follow(t, panel, state.sheet(), travel)
            .transition(Transition::offset(s.none, s.xl).combined(Transition::opacity()))
            .token_motion(spring)
            .transition_motion(spring, spring);
        let layer = layer.justify_end().pb(parts.inset).child(panel);
        return vec![scrim, motion::backdrop(t, layer)];
    }
    let Some(opener) = state.opener() else {
        let layer = layer.padding(s.md).align(Align::Center).center();
        let panel = motion::overlay_by(t, panel, width, motion::centre());
        return vec![scrim, motion::backdrop(t, layer.child(panel))];
    };
    let side = side(kind);
    let origin = Vec2::new(0.0, if side == Side::Top { 1.0 } else { 0.0 });
    let panel = panel.anchored_fit(opener.to_owned(), side, Align::Start, s.xs);
    vec![scrim, motion::overlay_by(t, panel, width, origin)]
}
