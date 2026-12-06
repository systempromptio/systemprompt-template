//! The cell area drawn: a clipped layer on the grid's own scroll in which
//! only the rows and columns in view (and an overscan) exist. Each row is
//! built once per workbook revision and column block, so a scroll step only
//! moves rows already built; the range, the active cell and the open draft
//! are drawn over the rows and never rebuild them.

use systemprompt_ui_components::locale::Catalogue;
use systemprompt_ui_components::text_field::TextFieldProps;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{
    Drag, El, Phase, TextEdit, WheelEvent, el, memo, row,
};
use systemprompt_ui_components::typography;

use super::calc::ShownKind;
use super::intent::{SheetHost, SheetReport};
use super::keys::{CELL_FIELD, GRID, field_key, grid_key};
use super::look::{Inks, inks, styled, tone};
use super::scroll::GridWindow;
use super::selection::GridPos;
use super::state::SheetState;
use super::words::SheetWords as W;

fn cell(t: &Tokens, s: &SheetState, at: (usize, usize), size: (f32, f32), ink: &Inks) -> El {
    let (line_at, col_at) = at;
    let base = row()
        .key(format!("sc{line_at}-{col_at}"))
        .w(size.0)
        .h(size.1)
        .px(t.layout.space.xs)
        .center_y()
        .border(t.layout.hairline, ink.rule);
    let look = s.look(line_at, col_at);
    let base = match look.and_then(|l| l.fill) {
        Some(fill) => base.fill(tone(t, fill, true)),
        None => base,
    };
    let shown = s.shown(line_at, col_at);
    if shown.kind == ShownKind::Empty {
        return base;
    }
    let mut words = match look {
        Some(look) => styled(t, s.size, shown.text, look),
        None => typography::body(t, s.size, shown.text).truncate(),
    };
    if shown.kind == ShownKind::Error {
        words = words.color(ink.error);
    }
    let base = base.child(words);
    if matches!(
        shown.kind,
        ShownKind::Number | ShownKind::Logical | ShownKind::Error
    ) {
        base.justify_end()
    } else {
        base
    }
}

fn line(t: &Tokens, s: &SheetState, r: usize, win: GridWindow, ink: &Inks) -> El {
    let (Some(rows), Some(cols)) = (s.track(0), s.track(1)) else {
        return el();
    };
    let tall = rows.size(r);
    // Why: a row sits at its place in the sheet, inside a layer the scroll
    // moves, so a scroll step changes one offset and reuses every row.
    let key = (s.rev, win.cols, tall.to_bits(), s.locale, s.size);
    memo(format!("sp{r}"), key, || {
        row()
            .key(format!("sp{r}"))
            .absolute(cols.start(win.cols.0), rows.start(r))
            .children(
                (win.cols.0..win.cols.1).map(|c| cell(t, s, (r, c), (cols.size(c), tall), ink)),
            )
    })
}

// Why: a box over cells, in the cell area's points.
pub(super) fn rect(s: &SheetState, from: GridPos, to: GridPos) -> Option<[f32; 4]> {
    let (rows, cols) = (s.track(0)?, s.track(1)?);
    let left = cols.start(from.col) - s.scroll[0];
    let top = rows.start(from.row) - s.scroll[1];
    let wide = cols.start(to.col + 1) - cols.start(from.col);
    let tall = rows.start(to.row + 1) - rows.start(from.row);
    Some([left, top, wide, tall])
}

fn cell_edit<S: SheetHost>(s: &mut S) -> &mut TextEdit {
    &mut s.sheet().cell_field
}

fn draft<S: SheetHost>(t: &Tokens, s: &SheetState, at: GridPos) -> Option<El> {
    let [left, top, wide, tall] = rect(s, at, at)?;
    let field = TextFieldProps::new("sheet-cell", W::EditCell.text(s.locale))
        .labelless()
        .input_key(CELL_FIELD)
        .view_with(t, &s.cell_field, cell_edit::<S>, |input| {
            input
                .on_change(|s: &mut S, _| s.sheet().mirror_from_cell())
                .on_key(field_key::<S>)
        });
    Some(
        el().key("sheet-draft")
            .absolute(left, top)
            .min_w(wide)
            .h(tall)
            .child(field),
    )
}

fn marks(s: &SheetState, ink: &Inks, t: &Tokens) -> Vec<El> {
    let sel = s.selection;
    let range = sel.range();
    let mut out = Vec::new();
    let from = GridPos {
        row: range.top,
        col: range.left,
    };
    let to = GridPos {
        row: range.bottom,
        col: range.right,
    };
    if let Some([left, top, wide, tall]) = rect(s, from, to) {
        out.push(
            el().key("sheet-range")
                .absolute(left, top)
                .w(wide)
                .h(tall)
                .fill(ink.range)
                .a11y_hidden(),
        );
    }
    if let Some([left, top, wide, tall]) = rect(s, sel.head, sel.head) {
        let edge = t.layout.edge * 2.0;
        out.push(
            el().key("sheet-active")
                .absolute(left, top)
                .w(wide)
                .h(tall)
                .border(edge, ink.active)
                .a11y_hidden(),
        );
    }
    out
}

fn pointer<S: SheetHost>(
    s: &mut S,
    d: &mut Drag,
    tx: &mut systemprompt_ui_components::theme::rune::Tx,
) {
    let sheet = s.sheet();
    let at = sheet.cell_at(d.x, d.y);
    match d.phase {
        Phase::Down if d.clicks >= 2 => {
            sheet.select(at, false);
            sheet.begin(None);
            if sheet.editing().is_some() {
                tx.focus(CELL_FIELD, false);
            }
        },
        Phase::Down => {
            sheet.select(at, false);
            tx.focus(GRID, false);
        },
        Phase::Move => sheet.select(at, true),
        Phase::Up => {},
    }
}

pub(crate) fn cells<S: SheetHost>(t: &Tokens, s: &SheetState) -> El {
    let ink = inks(t);
    let win = s.window();
    let sheet = el()
        .key("sheet-layer")
        .absolute(-s.scroll[0], -s.scroll[1])
        .children((win.rows.0..win.rows.1).map(|r| line(t, s, r, win, &ink)));
    let mut layer: Vec<El> = vec![sheet];
    layer.extend(marks(s, &ink, t));
    layer.extend(super::peers::peer_marks(t, s));
    if let Some(at) = s.editing
        && let Some(field) = draft::<S>(t, s, at)
    {
        layer.push(field);
    }
    el().key(GRID)
        .role("grid")
        .label(W::Grid.text(s.locale))
        .grow(1.0)
        .h_full()
        .clip_rounded(t.layout.radius_none)
        .focusable(true)
        .children(layer)
        .on_layout(|s: &mut S, r: [f32; 4]| s.sheet().set_viewport(r[2], r[3]))
        .on_wheel(|s: &mut S, e: WheelEvent, _| {
            s.sheet().scroll_by(-e.dx, -e.dy);
            true
        })
        .on_drag(pointer::<S>)
        .on_key(grid_key::<S>)
        .on_paste(|s: &mut S, text: &str, _| {
            s.sheet_report(SheetReport::Pasted(text.to_owned()));
        })
}
