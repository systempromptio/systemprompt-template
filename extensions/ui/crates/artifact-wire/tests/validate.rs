//! Validation refuses nesting, ragged rows, duplicate ids and a projection
//! into the wrong kind.

use serde_json::Value;
use systemprompt_artifact_wire::{
    Action, ActionRun, Binding, Block, BlockSpan, Body, Cell, Column, Freshness, KeptArtifact,
    Path, Projection, WireError, validate,
};

const fn text() -> Body {
    Body::Text {
        markdown: String::new(),
    }
}

const fn block(body: Body) -> Block {
    Block {
        title: None,
        span: BlockSpan::One,
        body,
    }
}

#[test]
fn a_plain_artifact_is_valid() {
    assert_eq!(validate(&KeptArtifact::new("t", text())), Ok(()));
}

#[test]
fn a_wrong_format_is_refused() {
    let mut a = KeptArtifact::new("t", text());
    a.format = "other/2".to_owned();
    assert_eq!(
        validate(&a),
        Err(WireError::WrongFormat("other/2".to_owned()))
    );
}

#[test]
fn a_nested_dashboard_is_refused() {
    let inner = Body::Dashboard {
        blocks: vec![block(text())],
    };
    let a = KeptArtifact::new(
        "t",
        Body::Dashboard {
            blocks: vec![block(text()), block(inner)],
        },
    );
    assert_eq!(validate(&a), Err(WireError::Nested { block: 1 }));
}

#[test]
fn ragged_rows_and_duplicate_columns_are_refused() {
    let column = |key: &str| Column {
        key: key.to_owned(),
        label: key.to_owned(),
        numeric: false,
    };
    let a = KeptArtifact::new(
        "t",
        Body::Table {
            columns: vec![column("a"), column("a")],
            rows: vec![vec![Cell::Empty]],
        },
    );
    let Err(WireError::Invalid(found)) = validate(&a) else {
        return assert!(validate(&a).is_err());
    };
    assert_eq!(found.len(), 2);
    assert!(found.iter().any(|i| i.at == "body.rows[0]"));
}

#[test]
fn duplicate_action_ids_are_refused() {
    let mut a = KeptArtifact::new("t", text());
    let prompt = || Action {
        id: "go".to_owned(),
        label: "Go".to_owned(),
        run: ActionRun::Prompt {
            text: "go".to_owned(),
        },
        confirm: true,
    };
    a.actions = vec![prompt(), prompt()];
    assert!(matches!(validate(&a), Err(WireError::Invalid(found)) if found[0].at == "actions[1]"));
}

#[test]
fn a_projection_into_another_kind_is_refused() {
    let mut a = KeptArtifact::new("t", text());
    a.binding = Path::parse("rows").ok().map(|rows| Binding {
        server: "s".to_owned(),
        tool: "t".to_owned(),
        input: Value::Null,
        projection: Projection::Table {
            rows,
            columns: Vec::new(),
        },
        freshness: Freshness::default(),
    });
    assert!(
        matches!(validate(&a), Err(WireError::Invalid(found)) if found[0].at == "binding.projection")
    );
}
