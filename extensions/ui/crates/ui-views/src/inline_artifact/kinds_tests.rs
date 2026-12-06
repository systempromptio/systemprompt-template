//! The three kinds that draw from a kept artifact: metrics as tiles with
//! their change toned, a dashboard placing its blocks with a nested one said
//! as such, and an image by its alt text, withheld when it is not inline.

use systemprompt_ui_components::dashboard_grid::Span;
use systemprompt_ui_components::image_view::ImageState;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::stat_tiles::DeltaTone;
use systemprompt_ui_sections::artifact::{
    ArtifactBody, Block, BlockSpan, Picture, PictureSource, Polarity, Tile, Value,
};
use systemprompt_ui_tour::probe::has;

use super::edit_tests::{Rec, look, rec, run};
use super::fixture_tests::{SIZES, table};
use super::keys::{block_cell_key, part_key};
use super::{dashboard, image, metrics};

fn tile(label: &str, value: f64, delta: Option<f64>) -> Tile {
    Tile {
        label: label.to_owned(),
        value: Value::Number(value),
        unit: Some("k".to_owned()),
        delta,
        good_when: Some(Polarity::Higher),
    }
}

fn tiles() -> ArtifactBody {
    ArtifactBody::Metrics {
        tiles: vec![
            tile("Revenue", 1_284.0, Some(12.4)),
            tile("Churn", 3.0, Some(-0.5)),
            tile("Seats", 40.0, None),
        ],
    }
}

fn picture(source: PictureSource) -> Picture {
    Picture {
        source,
        alt: "Revenue by region".to_owned(),
        caption: Some("Q3".to_owned()),
        width: Some(640),
        height: Some(360),
    }
}

fn expanded(size: SizeClass, body: ArtifactBody) -> Rec {
    let mut r = rec(size, body);
    look(&mut r, |l| l.expanded = true);
    r
}

#[test]
fn metrics_draw_one_tile_each_at_every_size() {
    for size in SIZES {
        let rt = run(expanded(size, tiles()));
        let key = part_key("art_1", "metrics");
        assert!(has(&rt, &key), "{size:?}");
        for i in 0..3 {
            assert!(has(&rt, &format!("{key}-tile-{i}")), "{size:?}: {i}");
        }
        assert!(!has(&rt, &format!("{key}-tile-3")), "{size:?}");
    }
}

#[test]
fn a_change_is_toned_by_the_direction_called_good() {
    assert_eq!(metrics::tone(2.0, Some(Polarity::Higher)), DeltaTone::Good);
    assert_eq!(metrics::tone(-2.0, Some(Polarity::Higher)), DeltaTone::Bad);
    assert_eq!(metrics::tone(-2.0, Some(Polarity::Lower)), DeltaTone::Good);
    assert_eq!(metrics::tone(2.0, Some(Polarity::Lower)), DeltaTone::Bad);
    assert_eq!(
        metrics::tone(0.0, Some(Polarity::Higher)),
        DeltaTone::Neutral
    );
    assert_eq!(metrics::tone(2.0, None), DeltaTone::Neutral);
    assert!(metrics::delta(12.4, None).shown.starts_with('+'));
    assert!(metrics::delta(-1.0, None).shown.starts_with('-'));
}

#[test]
fn a_dashboard_places_its_blocks_and_says_a_nested_one() {
    let blocks = vec![
        Block {
            title: Some("Headline".to_owned()),
            span: BlockSpan::Full,
            body: tiles(),
        },
        Block {
            title: Some("Markets".to_owned()),
            span: BlockSpan::Two,
            body: table(),
        },
        Block {
            title: None,
            span: BlockSpan::One,
            body: ArtifactBody::Dashboard { blocks: Vec::new() },
        },
    ];
    for size in SIZES {
        let rt = run(expanded(
            size,
            ArtifactBody::Dashboard {
                blocks: blocks.clone(),
            },
        ));
        assert!(has(&rt, &part_key("art_1", "dashboard")), "{size:?}");
        for i in 0..3 {
            assert!(has(&rt, &block_cell_key("art_1", i)), "{size:?}: {i}");
        }
        assert!(has(&rt, &part_key("art_1-block-2", "nested")), "{size:?}");
    }
    assert_eq!(dashboard::span(BlockSpan::Two), Span::Two);
}

#[test]
fn an_image_is_named_by_its_alt_and_withheld_unless_inline() {
    let inline = picture(PictureSource::Inline {
        media_type: "image/png".to_owned(),
        base64: "iVBORw0KGgo=".to_owned(),
    });
    for size in SIZES {
        let rt = run(expanded(size, ArtifactBody::Image(inline.clone())));
        let key = part_key("art_1", "image");
        assert!(has(&rt, &key), "{size:?}");
        assert!(has(&rt, &format!("{key}-alt")), "{size:?}");
    }
    assert_eq!(
        image::state(&inline),
        ImageState::Ready {
            width: 640,
            height: 360
        }
    );
    let url = picture(PictureSource::Url("https://example.test/a.png".to_owned()));
    assert_eq!(image::state(&url), ImageState::Withheld);
    let doc = picture(PictureSource::Document("doc_1".to_owned()));
    assert_eq!(image::state(&doc), ImageState::Withheld);
}
