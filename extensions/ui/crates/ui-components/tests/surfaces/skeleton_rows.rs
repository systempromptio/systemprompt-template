use systemprompt_ui_components::list_row::ListRow;
use systemprompt_ui_components::skeleton::{RowKind, skeleton_list};
use systemprompt_ui_components::theme::rune::{Cx, El, col, text};

use crate::{busy, element, runtime, settle};

#[derive(Default)]
struct State {
    loaded: bool,
    kind: RowKind,
}

const ROWS: usize = 4;

// Why: the two trees reach the same fractional row height by different
// sums, and the rounding drifts by about a sixtieth of a point over four
// tall rows; a twentieth of a point is a tenth of a device pixel at 2x, so
// it is no visible shift.
const NO_SHIFT: f32 = 0.05;

fn same(a: &[[f32; 4]], b: &[[f32; 4]]) -> bool {
    a.len() == b.len()
        && a.iter()
            .zip(b)
            .all(|(x, y)| x.iter().zip(y).all(|(p, q)| (p - q).abs() < NO_SHIFT))
}

fn real(kind: RowKind, i: usize, t: &systemprompt_ui_components::theme::Tokens) -> El {
    let row = ListRow::new(format!("row-{i}"), format!("Session {i}"));
    match kind {
        RowKind::ListRow => row,
        RowKind::ListRowSubtitled => row.subtitle("2 hours ago"),
        RowKind::ListRowTall => row.subtitle("2 hours ago").tall(),
    }
    .build(t)
}

fn view(s: &State, cx: &mut Cx<State>) -> El {
    let t = crate::tokens(cx);
    let list = if s.loaded {
        col()
            .key("sessions")
            .w_full()
            .children((0..ROWS).map(|i| real(s.kind, i, t)))
    } else {
        skeleton_list(t, "sessions", "Loading sessions", s.kind, ROWS)
    };
    col()
        .w_full()
        .child(list)
        .child(text("Footer").key("after"))
}

#[test]
fn swapping_skeleton_rows_for_the_loaded_rows_moves_nothing() {
    for kind in [
        RowKind::ListRow,
        RowKind::ListRowSubtitled,
        RowKind::ListRowTall,
    ] {
        let mut rt = runtime(
            State {
                loaded: false,
                kind,
            },
            view,
        );
        assert!(busy(&rt, "sessions"), "the skeleton list is busy");
        let before: Vec<[f32; 4]> = (0..ROWS)
            .map(|i| element(&rt, &format!("row-{i}")).rect)
            .collect();
        let footer = element(&rt, "after").rect;
        rt.state.loaded = true;
        rt.invalidate();
        settle(&mut rt);
        let after: Vec<[f32; 4]> = (0..ROWS)
            .map(|i| element(&rt, &format!("row-{i}")).rect)
            .collect();
        assert!(
            same(&before, &after),
            "{kind:?}: a row moved: {before:?} then {after:?}"
        );
        let footer_after = element(&rt, "after").rect;
        assert!(
            same(&[footer], &[footer_after]),
            "{kind:?}: what follows the list moved: {footer:?} then {footer_after:?}"
        );
    }
}
