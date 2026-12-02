//! The palette's search field and its list: the keys that move the active
//! row, run it and close the palette, and the virtual rows the list draws.

use std::borrow::Cow;
use std::rc::Rc;

use super::rank::Line;
use super::{OnIntent, PaletteEntry, PaletteState, view};
use crate::theme::Tokens;
use crate::theme::rune::{El, GrowthSpec, Key, KeyEvent, ScrollSpec, Tx, col, el};
use crate::theme::rune_kit::TextInput;

// Why: how many lines show before the list scrolls.
const VISIBLE: usize = 9;

// Why: What the field and the rows share: the tokens (owned, since a virtual
// row is built later than the view that declares it), the palette's key and
// name, and the caller's state and intent.
pub(super) struct Ctx<S> {
    pub t: Rc<Tokens>,
    pub key: String,
    pub label: String,
    pub access: fn(&mut S) -> &mut PaletteState,
    pub intent: Rc<OnIntent<S>>,
    pub on_close: fn(&mut S),
}

// Why: The search field, focused when the palette opens. Up and Down move
// the active row (wrapping), Return runs it, Escape closes the palette.
// `ids` pairs each row's id with whether it may run; Return on one that
// may not leaves the palette open on its reason.
pub(super) fn field<S: 'static>(
    ctx: &Ctx<S>,
    state: &PaletteState,
    placeholder: &str,
    ids: Rc<Vec<(String, bool)>>,
) -> El {
    let t = &ctx.t;
    let (access, intent, key) = (ctx.access, Rc::clone(&ctx.intent), ctx.key.clone());
    let on_close = ctx.on_close;
    let input = TextInput::new(&state.search)
        .plain()
        .leading_icon(t.kit.glyph.search)
        .width(None)
        .height(t.layout.space.xxl)
        .placeholder(placeholder.to_owned())
        .label(ctx.label.clone())
        .on_edit(move |s: &mut S| &mut access(s).search)
        .on_change(move |s: &mut S, _| access(s).active = 0)
        .on_key(move |s: &mut S, ev: &KeyEvent, tx: &mut Tx| {
            let p = access(s);
            let n = ids.len();
            match ev.key {
                Key::Escape => {
                    p.close();
                    on_close(s);
                },
                Key::Down if n > 0 => {
                    p.active = (p.active + 1) % n;
                    tx.scroll_into_view(option_key(&key, &ids[p.active].0));
                },
                Key::Up if n > 0 => {
                    p.active = (p.active + n - 1) % n;
                    tx.scroll_into_view(option_key(&key, &ids[p.active].0));
                },
                Key::Enter => {
                    let chosen = ids
                        .get(p.active)
                        .filter(|(_, runs)| *runs)
                        .map(|(id, _)| id.clone());
                    if let Some(id) = chosen {
                        p.close();
                        intent(s, &id);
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

fn option_key(palette: &str, id: &str) -> String {
    format!("{palette}-option-{id}")
}

fn line_key(palette: &str, entries: &[PaletteEntry], line: &Line) -> String {
    match line {
        Line::Header(group) => format!("{palette}-group-{group}"),
        Line::Row(hit) => option_key(palette, &entries[hit.index].id),
    }
}

// Why: The list, as tall as its lines up to [`VISIBLE`] and scrolling past
// that; only the lines in view mount.
pub(super) fn results<S: 'static>(
    ctx: &Ctx<S>,
    state: &PaletteState,
    entries: &[PaletteEntry],
    lines: Vec<Line>,
) -> El {
    let t = Rc::clone(&ctx.t);
    let s = &t.layout.space;
    let row_h = s.xl;
    let shown = lines.len().min(VISIBLE);
    let entries: Rc<Vec<PaletteEntry>> = Rc::new(entries.to_vec());
    let lines = Rc::new(lines);
    let active = state.active;
    let positions: Rc<Vec<Option<usize>>> = Rc::new(
        lines
            .iter()
            .scan(0, |next, l| {
                Some(match l {
                    Line::Row(_) => {
                        *next += 1;
                        Some(*next - 1)
                    },
                    Line::Header(_) => None,
                })
            })
            .collect(),
    );
    let (keys_of, key_entries, key_palette) =
        (Rc::clone(&lines), Rc::clone(&entries), ctx.key.clone());
    let (access, intent, palette) = (ctx.access, Rc::clone(&ctx.intent), ctx.key.clone());
    let row_t = Rc::clone(&t);
    let rows = col()
        .key(format!("{}-rows", ctx.key))
        .role("listbox")
        .label(ctx.label.clone())
        .w_full()
        .growth(GrowthSpec::default())
        .virtual_rows(
            lines.len(),
            row_h,
            move |_: &S, i| Cow::Owned(line_key(&key_palette, &key_entries, &keys_of[i])),
            move |_: &S, i| match &lines[i] {
                Line::Header(group) => {
                    view::header(&row_t, group).key(format!("{palette}-group-{group}"))
                },
                Line::Row(hit) => {
                    let entry = &entries[hit.index];
                    let at = positions[i].unwrap_or_default();
                    let (id, intent) = (entry.id.clone(), Rc::clone(&intent));
                    let drawn = view::option(&row_t, entry, &hit.matched, at == active)
                        .key(option_key(&palette, &entry.id));
                    if entry.unavailable.is_some() {
                        return drawn;
                    }
                    drawn.on_press(move |s: &mut S| {
                        access(s).close();
                        intent(s, &id);
                    })
                },
            },
        )
        .virtual_rows_version((state.query().to_owned(), active));
    col()
        .key(format!("{}-results", ctx.key))
        .w_full()
        .h(row_h * shown as f32)
        .px(s.xs)
        .scroll(ScrollSpec::default())
        .child(rows)
}
