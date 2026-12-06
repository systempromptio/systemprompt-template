//! The parts an inline block draws per kind and size class: collapsed under
//! a fade, expanded without one, a skeleton before the body, and a failed
//! read with Retry.

use systemprompt_artifact_wire::ListItem;
use systemprompt_ui_sections::artifact::{ArtifactBody, ArtifactProblem};

use super::fixture_tests::{SIZES, app, block_view, present, run, sorted, table};
use super::keys::{block_key, part_key, sort_key};

#[test]
fn a_collapsed_table_draws_its_head_controls_and_fade_at_every_size() {
    for size in SIZES {
        let rt = run(app(size, Some(table())), block_view);
        for part in [
            "head", "title", "kind", "version", "toggle", "open", "copy", "fade", "expand",
        ] {
            assert!(present(&rt, &part_key("art_1", part)), "{size:?}: {part}");
        }
        assert!(present(&rt, &block_key("art_1")), "{size:?}");
    }
}

#[test]
fn an_expanded_sorted_table_has_no_fade_and_says_its_sort() {
    for size in SIZES {
        let mut fixture = app(size, Some(table()));
        sorted(&mut fixture);
        let rt = run(fixture, block_view);
        assert!(!present(&rt, &part_key("art_1", "fade")), "{size:?}");
        assert!(present(&rt, &sort_key("art_1", "revenue")), "{size:?}");
        assert!(present(&rt, &part_key("art_1", "filter")), "{size:?}");
    }
}

#[test]
fn a_list_draws_its_body() {
    let list = ArtifactBody::List {
        items: vec![ListItem {
            title: "Ship it".to_owned(),
            detail: None,
            done: Some(false),
        }],
    };
    for size in SIZES {
        let rt = run(app(size, Some(list.clone())), block_view);
        assert!(present(&rt, &part_key("art_1", "body")), "{size:?}");
    }
}

#[test]
fn a_reference_alone_draws_a_skeleton() {
    for size in SIZES {
        let rt = run(app(size, None), block_view);
        assert!(present(&rt, &part_key("art_1", "skeleton")), "{size:?}");
        assert!(present(&rt, &part_key("art_1", "open")), "{size:?}");
    }
}

#[test]
fn a_failed_read_says_so_with_retry() {
    let mut fixture = app(SIZES[1], None);
    fixture.problem = Some(ArtifactProblem::Unreadable);
    let rt = run(fixture, block_view);
    assert!(present(&rt, &part_key("art_1", "problem")));
    assert!(present(&rt, &part_key("art_1", "retry")));
}
