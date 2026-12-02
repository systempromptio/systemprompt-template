//! Tests for the file drop: the hover hint's folder and count, and the
//! upload a drop makes.

use std::path::PathBuf;

use super::*;

fn reports() -> DropFolder {
    DropFolder {
        id: "fld_reports".to_owned(),
        name: "Reports".to_owned(),
    }
}

fn paths(names: &[&str]) -> Vec<PathBuf> {
    names.iter().map(PathBuf::from).collect()
}

#[test]
fn a_drag_over_a_folder_names_it_and_counts_its_files() {
    let mut drop = FileDrop::default();
    let carried = paths(&["/home/ana/a.pdf", "/home/ana/b.pdf", "/home/ana/a.pdf"]);
    drop.hovered(Some(&reports()), true, Some(carried.as_slice()));
    assert_eq!(
        drop.hover,
        DropHover::Over {
            folder: reports(),
            count: 2
        }
    );
    assert_eq!(drop.target(), Some(&reports()));
}

#[test]
fn leaving_or_carrying_nothing_shows_no_hint() {
    let mut drop = FileDrop::default();
    let carried = paths(&["/home/ana/a.pdf"]);
    drop.hovered(Some(&reports()), true, Some(carried.as_slice()));
    drop.hovered(Some(&reports()), false, Some(carried.as_slice()));
    assert_eq!(drop.hover, DropHover::Idle);
    drop.hovered(Some(&reports()), true, None);
    assert_eq!(drop.hover, DropHover::Idle);
    drop.hovered(None, true, Some(carried.as_slice()));
    assert_eq!(drop.hover, DropHover::Idle);
}

#[test]
fn a_drop_uploads_each_file_once_to_the_folder_and_clears_the_hint() {
    let mut drop = FileDrop::default();
    let carried = paths(&["/home/ana/a.pdf", "/home/ana/./a.pdf", "/home/ana/b.txt"]);
    drop.hovered(Some(&reports()), true, Some(carried.as_slice()));
    let upload = drop.dropped(Some(&reports()), &carried);
    assert_eq!(
        upload,
        Some(DropUpload {
            folder: reports(),
            paths: paths(&["/home/ana/a.pdf", "/home/ana/b.txt"]),
        })
    );
    assert_eq!(drop.hover, DropHover::Idle);
}

#[test]
fn a_drop_with_no_folder_or_no_file_uploads_nothing() {
    let mut drop = FileDrop::default();
    assert_eq!(drop.dropped(None, &paths(&["/home/ana/a.pdf"])), None);
    assert_eq!(drop.dropped(Some(&reports()), &[]), None);
}
