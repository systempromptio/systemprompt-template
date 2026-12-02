//! Element-tree tests of the sheet dialog: a centred card at Regular and a
//! full sheet with its buttons at the foot at Compact, Escape answered by an
//! open inner popup first, every way of leaving asking the guard, and the
//! guard's question with Keep editing focused and Escape keeping the edits.

use crate::mention_field::harness::{
    SIZE, by_role, click, focused, has, key, press_at, runtime, tokens,
};
use crate::size_class::SizeClass;
use crate::theme::rune::{Cx, El, Key, col, text};
use crate::theme::rune_kit::root;

use super::{Guard, Outcome, SheetAction, SheetDialog};

#[derive(Default)]
struct Page {
    guard: Guard,
    asking: bool,
    compact: bool,
    left: Vec<Outcome>,
    kept: u32,
    discarded: u32,
    saved: u32,
}

fn view(s: &Page, cx: &mut Cx<Page>) -> El {
    let t = tokens(cx);
    let mut layer = Vec::new();
    SheetDialog::new("task", "Edit task")
        .description("A task an agent runs on a schedule.")
        .size_class(if s.compact {
            SizeClass::Compact
        } else {
            SizeClass::Regular
        })
        .open(true)
        .guard(s.guard)
        .asking(s.asking)
        .child(text("Body").key("detail"))
        .action(SheetAction::new("cancel", "Cancel", |p: &mut Page| {
            p.left.push(Outcome::Close)
        }))
        .action(
            SheetAction::new("save", "Save task", |p: &mut Page| p.saved += 1)
                .kind(crate::button::ButtonKind::Primary),
        )
        .on_leave(|p: &mut Page, o| {
            p.left.push(o);
            p.asking = o == Outcome::Confirm;
        })
        .on_keep(|p: &mut Page| {
            p.kept += 1;
            p.asking = false;
        })
        .on_discard(|p: &mut Page| p.discarded += 1)
        .build(t, &mut layer);
    root(col(), layer)
}

fn bounds(rt: &crate::theme::rune::Runtime<Page>, k: &str) -> (f32, f32, f32, f32) {
    let e = rt
        .elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some(k))
        .unwrap_or_else(|| panic!("no {k}"));
    let [x, y, w, h] = e.rect;
    (x, y, w, h)
}

#[test]
fn at_regular_it_is_a_centred_modal_card_narrower_than_the_window() {
    let rt = runtime(Page::default(), view);
    let tree = rt.accessibility_json();
    let dialog = by_role(&tree, "dialog").expect("open");
    assert!(has(dialog, "modal"), "{dialog:#}");
    let (x, _, w, _) = bounds(&rt, "task-dialog");
    assert!(w < SIZE.0 && x > 0.0, "a card, {x} {w}");
}

#[test]
fn at_compact_it_is_a_full_sheet_with_its_buttons_pinned_to_the_foot() {
    let rt = runtime(
        Page {
            compact: true,
            ..Page::default()
        },
        view,
    );
    let (x, y, w, h) = bounds(&rt, "task-dialog");
    assert!(x.abs() < 0.5 && y.abs() < 0.5 && (w - SIZE.0).abs() < 0.5 && (h - SIZE.1).abs() < 0.5);
    let (_, sy, _, sh) = bounds(&rt, "save");
    assert!(
        sy + sh > SIZE.1 - SIZE.1 / 4.0,
        "save sits at the foot, {sy}"
    );
}

#[test]
fn a_clean_dialog_closes_on_escape_the_close_button_and_the_backdrop() {
    let mut rt = runtime(Page::default(), view);
    key(&mut rt, Key::Escape);
    click(&mut rt, "close");
    press_at(&mut rt, 2.0, 2.0);
    assert_eq!(
        rt.state.left,
        [Outcome::Close, Outcome::Close, Outcome::Close]
    );
}

#[test]
fn an_open_inner_popup_owns_escape() {
    let guard = Guard {
        dirty: true,
        inner_open: true,
    };
    let mut rt = runtime(
        Page {
            guard,
            ..Page::default()
        },
        view,
    );
    key(&mut rt, Key::Escape);
    assert_eq!(rt.state.left, [Outcome::CloseInner]);
}

#[test]
fn a_dirty_dialog_asks_keeps_on_escape_and_discards_on_its_answer() {
    let guard = Guard {
        dirty: true,
        inner_open: false,
    };
    let mut rt = runtime(
        Page {
            guard,
            ..Page::default()
        },
        view,
    );
    key(&mut rt, Key::Escape);
    assert_eq!(rt.state.left, [Outcome::Confirm]);
    let tree = rt.accessibility_json();
    let ask = by_role(&tree, "alert-dialog").expect("the question");
    assert_eq!(
        ask.get("name").and_then(|n| n.as_str()),
        Some("Discard changes?")
    );
    assert_eq!(focused(&rt).as_deref(), Some("keep"));
    key(&mut rt, Key::Escape);
    assert_eq!(rt.state.kept, 1);
    assert!(by_role(&rt.accessibility_json(), "alert-dialog").is_none());
    click(&mut rt, "close");
    click(&mut rt, "discard");
    assert_eq!(rt.state.discarded, 1);
}

#[test]
fn focus_stays_inside_the_dialog() {
    let mut rt = runtime(Page::default(), view);
    for _ in 0..6 {
        key(&mut rt, Key::Tab);
        let at = focused(&rt).unwrap_or_default();
        assert!(
            ["close", "cancel", "save"].contains(&at.as_str()),
            "focus left for {at}"
        );
    }
    click(&mut rt, "save");
    assert_eq!(rt.state.saved, 1);
}
