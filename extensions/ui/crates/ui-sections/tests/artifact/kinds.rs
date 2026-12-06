// The kinds a kept artifact adds, and which kinds a person can edit.

use systemprompt_ui_sections::artifact::{
    ArtifactBody, Block, BlockSpan, BodyKind, Picture, PictureSource, Polarity, Tile, Value,
    editable,
};

use super::{table, text};

fn picture() -> ArtifactBody {
    ArtifactBody::Image(Picture {
        source: PictureSource::Url("u".into()),
        alt: "A map".into(),
        caption: None,
        width: Some(4),
        height: Some(3),
    })
}

fn metrics() -> ArtifactBody {
    ArtifactBody::Metrics {
        tiles: vec![Tile {
            label: "Open".into(),
            value: Value::Number(4.0),
            unit: None,
            delta: Some(-1.0),
            good_when: Some(Polarity::Lower),
        }],
    }
}

fn block(body: ArtifactBody) -> Block {
    Block {
        title: None,
        span: BlockSpan::default(),
        body,
    }
}

#[test]
fn the_three_new_kinds_name_themselves() {
    assert_eq!(metrics().kind(), BodyKind::Metrics);
    assert_eq!(picture().kind(), BodyKind::Image);
    let board = ArtifactBody::Dashboard {
        blocks: vec![block(metrics())],
    };
    assert_eq!(board.kind(), BodyKind::Dashboard);
}

#[test]
fn only_a_dashboard_block_is_nested() {
    assert!(!block(table()).nested());
    assert!(block(ArtifactBody::Dashboard { blocks: vec![] }).nested());
    assert_eq!(BlockSpan::default(), BlockSpan::One);
}

#[test]
fn text_tables_and_lists_are_editable_and_nothing_else() {
    for kind in [BodyKind::Text, BodyKind::Table, BodyKind::List] {
        assert!(editable(kind), "{kind:?}");
    }
    for kind in [
        BodyKind::Chart,
        BodyKind::Form,
        BodyKind::Metrics,
        BodyKind::Dashboard,
        BodyKind::Image,
    ] {
        assert!(!editable(kind), "{kind:?}");
    }
    assert_eq!(text("x").kind(), BodyKind::Text);
}
