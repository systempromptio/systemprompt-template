//! Every kind round-trips, and the engine's session artifact bodies decode.

use serde_json::json;
use systemprompt_artifact_wire::{
    Block, BlockSpan, Body, Cell, ChartKind, Column, FieldControl, FormField, ImageSource,
    KeptArtifact, ListItem, Point, Polarity, Series, Tile,
};

pub(crate) fn every_kind() -> Vec<Body> {
    vec![
        Body::Text {
            markdown: "# Hello".to_owned(),
        },
        Body::Table {
            columns: vec![Column {
                key: "n".to_owned(),
                label: "Name".to_owned(),
                numeric: false,
            }],
            rows: vec![vec![Cell::Text("Ada".to_owned())], vec![Cell::Empty]],
        },
        Body::List {
            items: vec![ListItem {
                title: "Ship".to_owned(),
                detail: None,
                done: Some(true),
            }],
        },
        Body::Chart {
            kind: ChartKind::Bar,
            x_label: Some("Month".to_owned()),
            y_label: None,
            series: vec![Series {
                name: "Sales".to_owned(),
                points: vec![Point {
                    label: "Jan".to_owned(),
                    value: 3.5,
                }],
            }],
        },
        Body::Form {
            fields: vec![FormField {
                key: "k".to_owned(),
                label: "Pick".to_owned(),
                kind: FieldControl::Select {
                    options: vec!["a".to_owned()],
                },
                required: true,
                placeholder: None,
            }],
            submit_label: Some("Send".to_owned()),
        },
        Body::Metrics {
            tiles: vec![Tile {
                label: "Spend".to_owned(),
                value: Cell::Number(12.0),
                unit: Some("USD".to_owned()),
                delta: Some(-2.0),
                good_when: Some(Polarity::Lower),
            }],
        },
        Body::Dashboard {
            blocks: vec![Block {
                title: Some("Notes".to_owned()),
                span: BlockSpan::Two,
                body: Body::Text {
                    markdown: "x".to_owned(),
                },
            }],
        },
        Body::Image {
            source: ImageSource::Inline {
                media_type: "image/png".to_owned(),
                base64: "AAAA".to_owned(),
            },
            alt: "A dot".to_owned(),
            caption: None,
            width: Some(1),
            height: Some(1),
        },
    ]
}

#[test]
fn every_kind_round_trips() {
    for body in every_kind() {
        let text = serde_json::to_string(&body).unwrap_or_default();
        let back: Result<Body, _> = serde_json::from_str(&text);
        assert_eq!(back.ok(), Some(body));
    }
}

#[test]
fn core_session_bodies_decode() {
    let shapes = [
        json!({"type":"text","markdown":"hi"}),
        json!({"type":"table","columns":[{"key":"a","label":"A","numeric":true}],"rows":[[1.5],[null]]}),
        json!({"type":"list","items":[{"title":"t","done":false},{"title":"u","detail":"d"}]}),
        json!({"type":"chart","kind":"pie","series":[{"name":"s","points":[{"label":"l","value":1.0}]}]}),
        json!({"type":"form","fields":[{"key":"k","label":"L","kind":{"type":"multiline"},"required":false}]}),
    ];
    for shape in shapes {
        let body: Result<Body, _> = serde_json::from_value(shape.clone());
        assert!(body.is_ok(), "{shape}");
        assert_eq!(
            body.ok()
                .map(|b| serde_json::to_value(b).unwrap_or_default()),
            Some(shape)
        );
    }
}

#[test]
fn a_block_span_defaults_to_one() {
    let block: Result<Block, _> =
        serde_json::from_value(json!({"body":{"type":"text","markdown":""}}));
    assert_eq!(block.ok().map(|b| b.span), Some(BlockSpan::One));
}

#[test]
fn unknown_fields_are_refused() {
    let mut value = serde_json::to_value(KeptArtifact::new(
        "t",
        Body::Text {
            markdown: String::new(),
        },
    ))
    .unwrap_or_default();
    value["surprise"] = json!(1);
    assert!(serde_json::from_value::<KeptArtifact>(value).is_err());
    let tile = json!({"label":"l","value":1,"colour":"red"});
    assert!(serde_json::from_value::<Tile>(tile).is_err());
}
