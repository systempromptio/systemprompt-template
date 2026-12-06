//! A result read through the MCP proxy has its data after a prose line, and
//! a projection over an empty collection reports its row paths unverified.

use serde_json::json;
use systemprompt_artifact_wire::{ColumnPick, Path, Projection, data_owned, json_in_text, project};

fn p(s: &str) -> Path {
    Path::parse(s).unwrap_or_default()
}

#[test]
fn the_json_after_a_prose_line_is_the_data() {
    let result = json!({"content": [{"type": "text", "text": "0 deals\n{\"deals\":[]}"}]});
    assert_eq!(data_owned(&result), json!({"deals": []}));
    let two = json!({"content": [{"type": "text", "text": "2 deals:\n[1, 2]"}]});
    assert_eq!(data_owned(&two), json!([1, 2]));
}

#[test]
fn structured_content_still_wins() {
    let result = json!({
        "structuredContent": {"deals": [1]},
        "content": [{"type": "text", "text": "x\n{\"deals\":[]}"}]
    });
    assert_eq!(data_owned(&result), json!({"deals": [1]}));
}

#[test]
fn garbage_is_not_data() {
    assert_eq!(json_in_text("no json here"), None);
    assert_eq!(json_in_text("prose\n{not json"), None);
    assert_eq!(json_in_text("prose\n{\"a\":1} trailing words"), None);
    assert_eq!(json_in_text("42"), None);
    assert_eq!(json_in_text("a {\"inline\": true} b"), None);
}

#[test]
fn an_empty_collection_leaves_its_columns_unverified() {
    let projection = Projection::Table {
        rows: p("deals"),
        columns: vec![ColumnPick {
            key: "t".to_owned(),
            label: "Title".to_owned(),
            path: p("titel"),
            numeric: false,
        }],
    };
    let empty = project(&json!({"deals": []}), &projection);
    assert_eq!(empty.missing, Vec::new());
    assert_eq!(empty.unverified, vec!["deals[].titel".to_owned()]);
    let held = project(&json!({"deals": [{"title": "A"}]}), &projection);
    assert_eq!(held.unverified, Vec::<String>::new());
    assert_eq!(held.missing[0].path, "deals[].titel");
    assert_eq!(held.missing[0].nearest, vec!["title".to_owned()]);
}
