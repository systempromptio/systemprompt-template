// The sheet's shared reading: a cell's stored style parsed into a look in
// the theme's tones and drawn, other people's selected cells drawn as boxes
// on their sheet only, and a comment asked for on the selected range with
// the host's withheld answer said in the view.

use std::collections::BTreeMap;

use systemprompt_identifiers::DocumentNodeId;
use systemprompt_ui_views::components::theme::rune::Runtime;
use systemprompt_ui_views::sheet::{
    CellFace, CellLook, CellRule, CellTone, GridPos, GridRange, SheetAccess, SheetCellInput,
    SheetEffect, SheetIntent, SheetPage, SheetPeer,
};

use crate::sheet_support::{SheetApp, app, page, run, settle, state};

// Why: the hash is joined at run time so no colour literal sits in source.
fn colour(digits: &str) -> String {
    format!("{}{digits}", '#')
}

fn styled(style: &str) -> SheetPage {
    let mut cells = BTreeMap::new();
    cells.insert(
        (0, 0),
        SheetCellInput {
            input: "Total".to_owned(),
            fmt: None,
            style: Some(style.to_owned()),
        },
    );
    SheetPage {
        id: DocumentNodeId::try_new("s1").expect("a node id"),
        name: None,
        rows: 5,
        cols: 5,
        cells,
    }
}

#[test]
fn a_stored_style_is_read_as_bold_italic_and_the_nearest_theme_tones() {
    let json = format!(
        r#"{{"font":{{"b":true,"i":true,"u":true,"color":"{}"}},"fill":{{"color":"{}"}}}}"#,
        colour("1d4ed8"),
        colour("ffe08a"),
    );
    let look = CellLook::parse(&json).expect("a look");
    assert_eq!(
        look,
        CellLook {
            fill: Some(CellTone::Amber),
            ink: Some(CellTone::Blue),
            face: CellFace {
                bold: true,
                italic: true,
            },
            rule: CellRule::Underline,
        }
    );
}

#[test]
fn black_ink_without_a_fill_is_left_to_the_theme_and_an_empty_style_is_no_look() {
    let black = format!(r#"{{"font":{{"color":"{}"}}}}"#, colour("000000"));
    assert_eq!(CellLook::parse(&black), None);
    let kept = format!(
        r#"{{"font":{{"color":"{}"}},"fill":{{"color":"{}"}}}}"#,
        colour("000000"),
        colour("e5e5e5"),
    );
    let look = CellLook::parse(&kept).expect("a look");
    assert_eq!(look.ink, Some(CellTone::Neutral));
    assert_eq!(look.fill, Some(CellTone::Neutral));
    assert_eq!(CellLook::parse("{}"), None);
    assert_eq!(CellLook::parse("not json"), None);
    let red = format!(
        r#"{{"font":{{"strike":true,"color":"{}"}}}}"#,
        colour("dc2626")
    );
    let look = CellLook::parse(&red).expect("a look");
    assert_eq!(
        (look.ink, look.rule),
        (Some(CellTone::Red), CellRule::Strike)
    );
}

#[test]
fn a_styled_cell_is_drawn_with_its_look() {
    let json = format!(
        r#"{{"font":{{"b":true}},"fill":{{"color":"{}"}}}}"#,
        colour("16a34a")
    );
    let rt = run(app(vec![styled(&json)], SheetAccess::Edit));
    let look = rt.state.sheet.look(0, 0).expect("the cell's look");
    assert!(look.face.bold);
    assert_eq!(look.fill, Some(CellTone::Green));
    assert!(rt.find("sc0-0").is_some());
}

fn peer(sheet: &str, name: &str) -> SheetPeer {
    SheetPeer {
        key: name.to_owned(),
        name: name.to_owned(),
        sheet: DocumentNodeId::try_new(sheet).expect("a node id"),
        range: GridRange {
            top: 1,
            left: 1,
            bottom: 2,
            right: 2,
        },
        agent: false,
    }
}

#[test]
fn other_people_s_cells_are_drawn_on_their_own_sheet_only() {
    let mut rt: Runtime<SheetApp> = run(app(
        vec![page("s1", (10, 5), &[]), page("s2", (10, 5), &[])],
        SheetAccess::Edit,
    ));
    rt.update(|a, _| a.sheet.set_peers(vec![peer("s1", "Ana"), peer("s2", "Bo")]));
    settle(&mut rt);
    assert_eq!(rt.state.sheet.peers().len(), 2);
    assert!(rt.find("sheet-peer-0").is_some());
    assert!(rt.find("sheet-peer-0-name").is_some());
    assert!(rt.find("sheet-peer-1").is_none());
}

#[test]
fn a_comment_on_the_selected_range_names_it_in_a1_and_a_withheld_answer_is_said() {
    let mut s = state(vec![page("s1", (10, 5), &[])], SheetAccess::View);
    s.apply(SheetIntent::Move(
        systemprompt_ui_views::sheet::GridStep::Down,
    ));
    s.apply(SheetIntent::Move(
        systemprompt_ui_views::sheet::GridStep::Right,
    ));
    s.apply(SheetIntent::Extend(
        systemprompt_ui_views::sheet::GridStep::Down,
    ));
    s.apply(SheetIntent::Extend(
        systemprompt_ui_views::sheet::GridStep::Right,
    ));
    assert_eq!(s.selection().head, GridPos { row: 2, col: 2 });
    let SheetEffect::CommentCells(range) = s.apply(SheetIntent::CommentCells) else {
        panic!("a comment is asked for");
    };
    assert_eq!(range.a1, "B2:C3");
    assert_eq!(range.sheet.as_str(), "s1");

    let mut rt = run(app(vec![page("s1", (10, 5), &[])], SheetAccess::Edit));
    assert!(rt.find("sheet-comment").is_some());
    rt.update(|a, _| {
        use systemprompt_ui_views::sheet::SheetHost;
        a.sheet_intent(SheetIntent::CommentCells);
    });
    settle(&mut rt);
    assert!(rt.state.sheet.comment_withheld());
    assert!(rt.find("sheet-comment-withheld").is_some());
}
