//! A comment's anchor in the drawer: a node the last preview read names, or
//! one only the live editor's blocks hold, resolves to its paragraph and
//! quote; a node neither holds is gone.

use systemprompt_harness::client::screen::drive::AnchorChoice;
use systemprompt_ui_sections::drive::model::Comment;
use systemprompt_ui_views::transcript::RowRef;

use super::super::drive::ui::thread_anchor;

fn mark(node: &str, excerpt: &str) -> AnchorChoice {
    AnchorChoice {
        node: node.to_owned(),
        excerpt: excerpt.to_owned(),
    }
}

fn on(node: &str) -> Comment {
    Comment {
        id: RowRef("c-1".to_owned()),
        author: "Ana".to_owned(),
        body: "Check this".to_owned(),
        at: None,
        resolved: false,
        reply: false,
        anchor: Some(node.to_owned()),
        parent: None,
    }
}

#[test]
fn an_anchor_the_preview_names_resolves_to_its_paragraph() {
    let marks = [mark("n1", "Plan"), mark("n2", "Last words")];
    let found = thread_anchor(&on("n2"), &marks, &[]).unwrap_or_else(|| panic!("no anchor"));
    assert_eq!(found.paragraph, Some(1));
    assert_eq!(found.quote, "Last words");
}

#[test]
fn an_anchor_written_as_a_read_line_with_its_hash_resolves() {
    let marks = [mark("n1", "Plan"), mark("n2", "Last words")];
    let found =
        thread_anchor(&on("n2:0a1b2c3d"), &marks, &[]).unwrap_or_else(|| panic!("no anchor"));
    assert_eq!(found.paragraph, Some(1));
}

#[test]
fn an_anchor_only_the_live_editor_holds_resolves() {
    let marks = [mark("n1", "Plan")];
    let live = [mark("n1", "Plan"), mark("n9", "Fresh paragraph")];
    let found = thread_anchor(&on("n9"), &marks, &live).unwrap_or_else(|| panic!("no anchor"));
    assert_eq!(found.paragraph, Some(1));
    assert_eq!(found.quote, "Fresh paragraph");
}

#[test]
fn an_anchor_neither_holds_is_gone() {
    let marks = [mark("n1", "Plan")];
    let live = [mark("n2", "Other")];
    let found = thread_anchor(&on("n7"), &marks, &live).unwrap_or_else(|| panic!("no anchor"));
    assert_eq!(found.paragraph, None);
    assert!(
        thread_anchor(
            &Comment {
                anchor: None,
                ..on("n1")
            },
            &marks,
            &live
        )
        .is_none()
    );
}
