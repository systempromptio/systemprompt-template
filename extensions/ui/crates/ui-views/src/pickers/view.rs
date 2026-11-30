//! The picker overlay: the command palette's centred panel over a frosted
//! scrim, entering and leaving on the overlay token, with focus held inside
//! it while it is open and handed back to its opener when it closes. The
//! search field drives it: typing filters at once, Up and Down move the
//! active row, Enter chooses, Escape closes. At Compact the panel spans the
//! window under its top edge, with touch-sized rows and no key hints.

use std::rc::Rc;

use systemprompt_ui_components::layout::hairline;
use systemprompt_ui_components::motion;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::surface::{self, Elevation, Notch};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{Align, El, Key, KeyEvent, Tx, col, el, row};
use systemprompt_ui_components::theme::rune_kit::TextInput;

use super::body::{self, DETAIL_EMS, PickerCtx, choose};
use super::row::option_key;
use super::{
    PickerHost, PickerIntent, PickerItem, PickerList, PickerState, Ranked, key_hints, ranked,
    strings,
};

pub const PICKER_KEY: &str = "picker";
// Why: the panel's width in body-text ems, the command palette's measure.
const MEASURE: f32 = 46.0;

/// What a picker draws from besides its state: the list as the host has
/// it, the size class, and the window's width.
pub struct PickerParts<'a> {
    pub list: &'a PickerList,
    pub size: SizeClass,
    pub width: f32,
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
    let room = (parts.width - s.md * 2.0).max(s.none);
    let base = t.kit.ty.ui.size * (MEASURE + if detail.is_some() { DETAIL_EMS } else { s.none });
    let width = if size.is_compact() || (room > s.none && room < base) {
        room
    } else {
        base
    };
    let content = match detail {
        Some(item) => row()
            .w_full()
            .child(col().grow(1.0).shrink().min_w(s.none).child(content))
            .child(body::detail(t, item)),
        None => content,
    };
    let mut panel = col()
        .key(format!("{PICKER_KEY}-panel"))
        .role("dialog")
        .label(strings::name(kind))
        .w(width)
        .max_w(width)
        .shrink()
        .fill(surface::fill(t, Elevation::Overlay))
        .clip_rounded(t.kit.radius.lg)
        .child(field(&ctx, state, ids))
        .child(
            el().w_full()
                .h(hairline(t))
                .fill(t.kit.c.border_base)
                .a11y_hidden(),
        )
        .child(content);
    if !size.is_compact() && listed {
        let hints: &[(&str, &str)] = &[
            ("Enter", strings::RUN),
            ("Up+Down", strings::MOVE),
            ("Esc", strings::CLOSE),
        ];
        panel = panel.child(
            row()
                .key(format!("{PICKER_KEY}-footer"))
                .w_full()
                .px(s.md)
                .py(s.xs)
                .border_sides([hairline(t), s.none, s.none, s.none], t.kit.c.border_base)
                .child(key_hints(t, hints)),
        );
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
    let mut layer = col()
        .key(format!("{PICKER_KEY}-layer"))
        .absolute(s.none, s.none)
        .w_full()
        .h_full()
        .padding(s.md);
    layer = if size.is_compact() {
        layer.pt(s.xxl).align(Align::Center)
    } else {
        layer.center()
    };
    let origin = motion::centre();
    vec![
        motion::backdrop(t, motion::frost(t, scrim)),
        motion::backdrop(t, layer.child(motion::overlay_by(t, panel, width, origin))),
    ]
}
