// The tree's lines and what the keyboard and a drag do over them: the
// order the rows draw in, the next row to focus, and where a dropped
// document lands.

use systemprompt_ui_views::knowledge::tree::{
    DocChildren, DocTreeIntent, LineKind, active_space, dropped, focus_after, space_lines,
    tree_lines,
};

use systemprompt_ui_views::transcript::RowRef;

use crate::knowledge_tree_states::{doc, folder, id, tree};

fn ids(lines: &[systemprompt_ui_views::knowledge::tree::TreeLine]) -> Vec<&str> {
    lines.iter().map(|l| l.id.as_str()).collect()
}

#[test]
fn lines_follow_the_open_rows_in_order() {
    let t = tree();
    let lines = tree_lines(&t);
    assert_eq!(
        ids(&lines),
        [
            "ops",
            "migrations",
            "mig-17",
            "mig-18",
            "backups",
            "runbooks",
            "handbook",
            "onboarding"
        ]
    );
    assert_eq!(lines[0].kind, LineKind::Space);
    assert_eq!(lines[2].depth, 2);
    assert_eq!(
        lines[2].parent.as_ref().map(RowRef::as_str),
        Some("migrations")
    );
    assert!(
        lines[5].expandable && !lines[5].open,
        "an unread folder can open"
    );
    assert!(!lines[7].writable, "a mirror is read only");
}

#[test]
fn a_document_without_children_does_not_open() {
    let t = tree();
    let lines = tree_lines(&t);
    assert!(
        !lines
            .iter()
            .find(|l| l.id.as_str() == "backups")
            .is_some_and(|l| l.expandable)
    );
}

#[test]
fn focus_moves_by_line_and_climbs_on_collapse() {
    let mut t = tree();
    assert_eq!(focus_after(&t, &DocTreeIntent::FocusNext), Some(id("ops")));
    t.focus = Some(id("mig-17"));
    assert_eq!(
        focus_after(&t, &DocTreeIntent::FocusNext),
        Some(id("mig-18"))
    );
    assert_eq!(
        focus_after(&t, &DocTreeIntent::FocusPrevious),
        Some(id("migrations"))
    );
    assert_eq!(focus_after(&t, &DocTreeIntent::FocusFirst), Some(id("ops")));
    assert_eq!(
        focus_after(&t, &DocTreeIntent::FocusLast),
        Some(id("onboarding"))
    );
    assert_eq!(
        focus_after(&t, &DocTreeIntent::Collapse(id("mig-17"))),
        Some(id("migrations"))
    );
    assert_eq!(
        focus_after(&t, &DocTreeIntent::Collapse(id("backups"))),
        Some(id("ops"))
    );
    assert_eq!(
        focus_after(&t, &DocTreeIntent::Expand(id("migrations"))),
        Some(id("mig-17"))
    );
    assert_eq!(
        focus_after(&t, &DocTreeIntent::Collapse(id("migrations"))),
        None
    );
}

#[test]
fn the_active_space_is_the_focused_rows_or_the_open_documents() {
    let mut t = tree();
    assert_eq!(active_space(&t, &tree_lines(&t)), Some(0));
    t.focus = Some(id("onboarding"));
    assert_eq!(active_space(&t, &tree_lines(&t)), Some(1));
    t.focus = None;
    t.current = None;
    assert_eq!(active_space(&t, &tree_lines(&t)), None);
}

#[test]
fn a_drop_lands_beside_or_inside_the_row_it_reaches() {
    let t = tree();
    let lines = space_lines(&t, 0);
    assert_eq!(
        ids(&lines),
        ["migrations", "mig-17", "mig-18", "backups", "runbooks"]
    );
    let down = dropped(&t, 3, 4).expect("backups past runbooks");
    assert_eq!(down.document, id("backups"));
    assert_eq!(down.parent, None);
    assert_eq!(down.index, 2);
    let into = dropped(&t, 3, 0).expect("backups up before migrations");
    assert_eq!((into.parent, into.index), (None, 0));
    let child = dropped(&t, 3, 2).expect("backups up before mig-18");
    assert_eq!(child.parent, Some(id("migrations")));
    assert_eq!(child.index, 1);
    assert_eq!(
        dropped(&t, 0, 1),
        None,
        "a folder never lands inside itself"
    );
}

#[test]
fn a_mirror_takes_no_drop() {
    let mut t = tree();
    t.focus = Some(id("onboarding"));
    assert_eq!(dropped(&t, 0, 0), None);
    t.spaces[1].documents =
        DocChildren::Ready(vec![doc("a", "A"), folder("b", "B", DocChildren::Unread)]);
    assert_eq!(dropped(&t, 0, 1), None);
}
