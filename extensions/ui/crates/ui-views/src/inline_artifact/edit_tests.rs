//! Editing in place: the controls each kind draws at each size class, the
//! intent each press sends (a tick, a cell under sort and filter, a row
//! sheet, the markdown), and Edit drawn disabled for a kind that cannot be
//! edited.

use systemprompt_artifact_wire::ListItem;
use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Embedded;
use systemprompt_ui_components::theme::rune::{Cx, El, Env, Key, KeyEvent, Runtime};
use systemprompt_ui_sections::artifact::{
    ArtifactBody, ArtifactIntent, ArtifactLook, ArtifactState, EditOp, EditTarget, SortDir,
    Sorting, Value,
};
use systemprompt_ui_tour::probe::{has, has_state, keyed_node, tokens};

use super::fixture_tests::{SIZES, id, table};
use super::keys::{
    cell_key, input_key, item_key, part_key, remove_item_key, remove_row_key, row_edit_key,
    tick_key,
};
use super::{ArtifactEdits, InlineHost, Lens, Route};

const STEP: f64 = 1.0 / 60.0;

pub(super) struct Rec {
    pub state: ArtifactState,
    pub edits: ArtifactEdits,
    pub size: SizeClass,
    pub sent: Vec<ArtifactIntent>,
}

fn send(rec: &mut Rec, intent: ArtifactIntent) {
    rec.sent.push(intent);
}

const fn edits(rec: &mut Rec) -> &mut ArtifactEdits {
    &mut rec.edits
}

pub(super) fn rec(size: SizeClass, body: ArtifactBody) -> Rec {
    let mut state = ArtifactState::default();
    state.hold(id(), "Revenue".to_owned(), 2, body);
    Rec {
        state,
        edits: ArtifactEdits::new(),
        size,
        sent: Vec::new(),
    }
}

pub(super) fn look(rec: &mut Rec, f: impl FnOnce(&mut ArtifactLook)) {
    if let Some(art) = rec.state.items.get_mut(&id()) {
        f(&mut art.look);
    }
}

fn view(rec: &Rec, _: &mut Cx<Rec>) -> El {
    let t = tokens(Embedded::Systemprompt, false);
    let art = rec.state.get(&id()).expect("held");
    let host = InlineHost {
        send: Route::Direct(send),
        edits: Lens::Direct(edits),
    };
    super::inline_artifact(t, (Locale::En, rec.size), art, (&rec.edits, None), host)
}

pub(super) fn run(rec: Rec) -> Runtime<Rec> {
    let mut rt = Runtime::new(rec, view, (720.0, 2400.0), Env::new(false, 2.0));
    rt.frame(0.0);
    rt
}

fn settle(rt: &mut Runtime<Rec>) {
    for _ in 0..30 {
        rt.frame(STEP);
    }
}

pub(super) fn click(rt: &mut Runtime<Rec>, key: &str) {
    let (x, y) = rt
        .find(key)
        .unwrap_or_else(|| panic!("{key} is not laid out"));
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    settle(rt);
}

pub(super) fn disabled(rt: &Runtime<Rec>, key: &str) -> bool {
    let tree = rt.accessibility_json();
    keyed_node(&tree, key).is_some_and(|n| has_state(n, "disabled"))
}

pub(super) fn checklist() -> ArtifactBody {
    let item = |title: &str, done| ListItem {
        title: title.to_owned(),
        detail: None,
        done: Some(done),
    };
    ArtifactBody::List {
        items: vec![item("Draft", false), item("Review", true)],
    }
}

fn markdown() -> ArtifactBody {
    ArtifactBody::Text {
        markdown: "## Plan\n\nShip it.".to_owned(),
    }
}

fn expanded(size: SizeClass, body: ArtifactBody) -> Rec {
    let mut r = rec(size, body);
    look(&mut r, |l| l.expanded = true);
    r
}

#[test]
fn a_table_draws_its_edit_controls_at_each_size() {
    for size in SIZES {
        let rt = run(expanded(size, table()));
        for key in [
            row_edit_key("art_1", 0),
            remove_row_key("art_1", 0),
            part_key("art_1", "add-row"),
            part_key("art_1", "edit"),
        ] {
            assert!(has(&rt, &key), "{size:?}: {key}");
        }
        let cell = has(&rt, &cell_key("art_1", 0, "region"));
        assert_eq!(cell, size != SizeClass::Compact, "{size:?}");
    }
}

#[test]
fn a_checklist_draws_ticks_items_and_add_at_each_size() {
    for size in SIZES {
        let rt = run(expanded(size, checklist()));
        for key in [
            tick_key("art_1", 0),
            item_key("art_1", 1),
            remove_item_key("art_1", 0),
            part_key("art_1", "add-item"),
        ] {
            assert!(has(&rt, &key), "{size:?}: {key}");
        }
    }
}

#[test]
fn a_tick_press_sends_a_tick() {
    let mut rt = run(expanded(SizeClass::Regular, checklist()));
    click(&mut rt, &tick_key("art_1", 0));
    let want = EditOp::Tick {
        index: 0,
        done: true,
    };
    assert!(
        rt.state
            .sent
            .iter()
            .any(|i| matches!(i, ArtifactIntent::Edit { op, .. } if *op == want)),
        "{:?}",
        rt.state.sent
    );
}

#[test]
fn a_cell_press_then_enter_sends_its_source_row_under_sort_and_filter() {
    let mut r = expanded(SizeClass::Regular, table());
    look(&mut r, |l| {
        l.filter = "us".to_owned();
        l.sort = Some(Sorting {
            column: "revenue".to_owned(),
            dir: SortDir::Descending,
        });
    });
    let mut rt = run(r);
    let cell = cell_key("art_1", 1, "region");
    click(&mut rt, &cell);
    let target = EditTarget::Cell {
        row: 1,
        column: "region".to_owned(),
    };
    assert!(
        rt.state
            .sent
            .iter()
            .any(|i| matches!(i, ArtifactIntent::BeginEdit { target: t, .. } if *t == target))
    );
    look(&mut rt.state, |l| l.edit.open = Some(target));
    rt.invalidate();
    settle(&mut rt);
    click(&mut rt, &input_key(&cell));
    rt.key(KeyEvent::from(Key::Enter));
    settle(&mut rt);
    let want = EditOp::SetCell {
        row: 1,
        column: "region".to_owned(),
        value: Value::Text("us-east".to_owned()),
    };
    assert!(
        rt.state
            .sent
            .iter()
            .any(|i| matches!(i, ArtifactIntent::Edit { op, .. } if *op == want)),
        "{:?}",
        rt.state.sent
    );
}

#[test]
fn a_compact_table_edits_through_the_row_sheet() {
    let mut rt = run(expanded(SizeClass::Compact, table()));
    assert!(!has(&rt, &input_key(&cell_key("art_1", 0, "region"))));
    click(&mut rt, &row_edit_key("art_1", 1));
    let target = EditTarget::Row { row: 1 };
    assert!(
        rt.state
            .sent
            .iter()
            .any(|i| matches!(i, ArtifactIntent::BeginEdit { target: t, .. } if *t == target))
    );
    look(&mut rt.state, |l| l.edit.open = Some(target));
    rt.invalidate();
    settle(&mut rt);
    assert!(has(&rt, &part_key("art_1", "row-sheet")));
}

#[test]
fn text_edit_seeds_the_area_and_save_sends_the_markdown() {
    let mut rt = run(rec(SizeClass::Regular, markdown()));
    click(&mut rt, &part_key("art_1", "edit"));
    assert!(rt.state.sent.iter().any(|i| matches!(
        i,
        ArtifactIntent::BeginEdit {
            target: EditTarget::Markdown,
            ..
        }
    )));
    look(&mut rt.state, |l| l.edit.open = Some(EditTarget::Markdown));
    rt.invalidate();
    settle(&mut rt);
    assert!(has(&rt, &part_key("art_1", "markdown-input")));
    click(&mut rt, &part_key("art_1", "save"));
    let want = EditOp::SetMarkdown {
        markdown: "## Plan\n\nShip it.".to_owned(),
    };
    assert!(
        rt.state
            .sent
            .iter()
            .any(|i| matches!(i, ArtifactIntent::Edit { op, .. } if *op == want)),
        "{:?}",
        rt.state.sent
    );
}

#[test]
fn edit_is_drawn_disabled_for_a_kind_that_cannot_be_edited() {
    let chart = ArtifactBody::Chart {
        plot: systemprompt_ui_sections::artifact::Plot::Bar,
        x_label: None,
        y_label: None,
        series: Vec::new(),
    };
    for size in SIZES {
        let rt = run(rec(size, chart.clone()));
        let key = part_key("art_1", "edit");
        assert!(has(&rt, &key), "{size:?}");
        assert!(disabled(&rt, &key), "{size:?}");
    }
}
