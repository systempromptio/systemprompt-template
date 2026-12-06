// Filtering and sorting a table's rows, and the text Copy writes.

use systemprompt_ui_sections::artifact::{
    ArtifactLook, ShownRow, SortDir, Sorting, next_sort, shown_rows, table_text,
};

use super::{columns, rows};

fn sorted(column: &str, dir: SortDir) -> ArtifactLook {
    ArtifactLook {
        sort: Some(Sorting {
            column: column.into(),
            dir,
        }),
        ..ArtifactLook::default()
    }
}

fn order(shown: &[ShownRow]) -> Vec<usize> {
    shown.iter().map(|row| row.index).collect()
}

#[test]
fn an_empty_filter_keeps_every_row_in_body_order() {
    assert_eq!(
        order(&shown_rows(&columns(), &rows(), &ArtifactLook::default())),
        [0, 1, 2, 3]
    );
}

#[test]
fn the_filter_matches_any_cell_ignoring_case_and_spaces_round_it() {
    let look = ArtifactLook {
        filter: "  EU ".into(),
        ..ArtifactLook::default()
    };
    assert_eq!(order(&shown_rows(&columns(), &rows(), &look)), [0, 3]);
    let number = ArtifactLook {
        filter: "7.5".into(),
        ..ArtifactLook::default()
    };
    assert_eq!(order(&shown_rows(&columns(), &rows(), &number)), [3]);
}

#[test]
fn numbers_sort_numerically_both_ways_with_empty_last() {
    assert_eq!(
        order(&shown_rows(
            &columns(),
            &rows(),
            &sorted("revenue", SortDir::Ascending)
        )),
        [3, 0, 1, 2]
    );
    assert_eq!(
        order(&shown_rows(
            &columns(),
            &rows(),
            &sorted("revenue", SortDir::Descending)
        )),
        [1, 0, 3, 2]
    );
}

#[test]
fn text_sorts_without_regard_to_case() {
    assert_eq!(
        order(&shown_rows(
            &columns(),
            &rows(),
            &sorted("region", SortDir::Ascending)
        )),
        [2, 3, 0, 1]
    );
}

#[test]
fn an_unknown_column_leaves_the_rows_unsorted() {
    assert_eq!(
        order(&shown_rows(
            &columns(),
            &rows(),
            &sorted("nope", SortDir::Descending)
        )),
        [0, 1, 2, 3]
    );
}

#[test]
fn the_copied_text_is_a_header_then_the_shown_rows_tab_separated() {
    let look = ArtifactLook {
        filter: "eu".into(),
        ..ArtifactLook::default()
    };
    let text = table_text(&columns(), &shown_rows(&columns(), &rows(), &look));
    assert_eq!(text, "REGION\tREVENUE\nEU West\t40\neu north\t7.5");
}

#[test]
fn a_header_press_cycles_ascending_descending_then_none() {
    let asc = next_sort(None, "revenue");
    assert_eq!(asc.as_ref().map(|s| s.dir), Some(SortDir::Ascending));
    let desc = next_sort(asc.as_ref(), "revenue");
    assert_eq!(desc.as_ref().map(|s| s.dir), Some(SortDir::Descending));
    assert_eq!(next_sort(desc.as_ref(), "revenue"), None);
    let other = next_sort(desc.as_ref(), "region");
    assert_eq!(
        other,
        Some(Sorting {
            column: "region".into(),
            dir: SortDir::Ascending
        })
    );
}
