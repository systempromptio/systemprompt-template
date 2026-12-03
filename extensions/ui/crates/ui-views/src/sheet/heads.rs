//! The frozen headers: the column letters above the cell area and the row
//! numbers beside it, which follow the grid's scroll on their own axis and
//! stay put on the other. Each header's trailing edge resizes its line.

use systemprompt_ui_components::locale::Catalogue;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{Drag, El, Phase, el, memo, row};
use systemprompt_ui_components::typography;

use super::intent::SheetHost;
use super::look::inks;
use super::selection::column_name;
use super::state::SheetState;
use super::words::SheetWords as W;

// Why: which axis a header strip walks: 0 the rows, 1 the columns.
const ROWS: usize = 0;
const COLS: usize = 1;

fn resize<S: SheetHost>(
    axis: usize,
    at: usize,
) -> impl Fn(&mut S, &mut Drag, &mut systemprompt_ui_components::theme::rune::Tx) + 'static {
    move |s: &mut S, d: &mut Drag, _| {
        let sheet = s.sheet();
        match d.phase {
            Phase::Down => d.data = sheet.track(axis).map_or(0.0, |t| t.size(at)),
            Phase::Move => {
                let travel = if axis == COLS { d.dx } else { d.dy };
                sheet.resize(axis, at, d.data + travel);
            },
            Phase::Up => {},
        }
    }
}

fn head<S: SheetHost>(t: &Tokens, s: &SheetState, axis: usize, i: usize) -> Option<El> {
    let track = s.track(axis)?;
    let other = s.metrics;
    let range = s.selection.range();
    let ink = inks(t);
    let (name, lit) = if axis == COLS {
        (column_name(i), i >= range.left && i <= range.right)
    } else {
        ((i + 1).to_string(), i >= range.top && i <= range.bottom)
    };
    let size = track.size(i);
    let at = track.start(i);
    let grip = t.layout.space.xs;
    let (label, grab) = if axis == COLS {
        (
            W::ColumnHead.say(s.locale, &[("name", &name)]),
            W::ResizeColumn.say(s.locale, &[("name", &name)]),
        )
    } else {
        (
            W::RowHead.say(s.locale, &[("number", &name)]),
            W::ResizeRow.say(s.locale, &[("number", &name)]),
        )
    };
    let handle = el()
        .key(format!("sg{axis}-{i}"))
        .label(grab)
        .on_drag(resize::<S>(axis, i));
    let (cell, handle) = if axis == COLS {
        let handle = handle.absolute(size - grip, 0.0).w(grip).h(other.row);
        (row().absolute(at, 0.0).w(size).h(other.row), handle)
    } else {
        let handle = handle.absolute(0.0, size - grip).w(other.head).h(grip);
        (row().absolute(0.0, at).w(other.head).h(size), handle)
    };
    let fill = if lit { ink.range } else { ink.head };
    Some(
        cell.key(format!("sh{axis}-{i}"))
            .role(if axis == COLS {
                "columnheader"
            } else {
                "rowheader"
            })
            .label(label)
            .center_y()
            .justify_center()
            .fill(fill)
            .border(t.layout.hairline, ink.rule)
            .child(
                typography::meta(t, s.size, name)
                    .color(t.kit.c.text_muted)
                    .a11y_hidden(),
            )
            .child(handle),
    )
}

fn strip<S: SheetHost>(t: &Tokens, s: &SheetState, axis: usize) -> El {
    let win = s.window();
    let (from, to) = if axis == COLS { win.cols } else { win.rows };
    let range = s.selection.range();
    // Why: a header sits at its place in the sheet inside a layer the scroll
    // moves, and is rebuilt only when the workbook or its highlight changes.
    let heads = (from..to).map(|i| {
        let lit = if axis == COLS {
            i >= range.left && i <= range.right
        } else {
            i >= range.top && i <= range.bottom
        };
        let key = (s.rev, lit, s.locale, s.size);
        memo(format!("sh{axis}-{i}"), key, || {
            head::<S>(t, s, axis, i).unwrap_or_else(el)
        })
    });
    let shift = -s.scroll[axis ^ 1];
    let layer = if axis == COLS {
        el().absolute(shift, 0.0)
    } else {
        el().absolute(0.0, shift)
    };
    let base = el()
        .key(format!("sheet-heads-{axis}"))
        .clip_rounded(t.layout.radius_none)
        .child(
            layer
                .key(format!("sheet-heads-layer-{axis}"))
                .children(heads),
        );
    if axis == COLS {
        base.grow(1.0).h(s.metrics.row)
    } else {
        base.w(s.metrics.head).h_full()
    }
}

pub(crate) fn column_heads<S: SheetHost>(t: &Tokens, s: &SheetState) -> El {
    let corner = el()
        .key("sheet-corner")
        .w(s.metrics.head)
        .h(s.metrics.row)
        .fill(inks(t).head)
        .a11y_hidden();
    row()
        .key("sheet-cols")
        .w_full()
        .child(corner)
        .child(strip::<S>(t, s, COLS))
}

pub(crate) fn row_heads<S: SheetHost>(t: &Tokens, s: &SheetState) -> El {
    strip::<S>(t, s, ROWS)
}
