//! The header's artifact count and its list, and the head's controls.

use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_sections::artifact::ArtifactState;

use super::fixture_tests::{SIZES, app, block_view, count_view, present, run, table};
use super::keys::{ARTIFACTS_COUNT_KEY, list_row_key, part_key};

#[test]
fn the_count_is_absent_with_no_artifact() {
    let mut fixture = app(SizeClass::Regular, Some(table()));
    fixture.state = ArtifactState::default();
    let rt = run(fixture, count_view);
    assert!(!present(&rt, ARTIFACTS_COUNT_KEY));
}

#[test]
fn the_count_shows_and_its_list_rows_are_keyed() {
    for size in SIZES {
        let mut fixture = app(size, Some(table()));
        fixture.state.list_open = true;
        let rt = run(fixture, count_view);
        assert!(present(&rt, ARTIFACTS_COUNT_KEY), "{size:?}");
        assert!(present(&rt, &list_row_key("art_1")), "{size:?}");
    }
}

#[test]
fn the_version_is_a_button_and_edit_is_offered_at_every_size() {
    for size in SIZES {
        let rt = run(app(size, Some(table())), block_view);
        let version = systemprompt_ui_tour::probe::find(&rt, &part_key("art_1", "version"));
        assert_eq!(version.role, "button", "{size:?}");
        assert!(present(&rt, &part_key("art_1", "edit")), "{size:?}");
    }
}

#[test]
fn open_and_copy_are_offered_at_every_size() {
    for size in SIZES {
        let rt = run(app(size, Some(table())), block_view);
        assert!(present(&rt, &part_key("art_1", "open")), "{size:?}");
        assert!(present(&rt, &part_key("art_1", "copy")), "{size:?}");
    }
}
