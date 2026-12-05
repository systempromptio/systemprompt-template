//! Each file kind and file action draws a glyph of its own, on the kit's
//! 16-point grid in the current colour.

use super::{DECK, DOWNLOAD, PDF, SHEET, TRASH, UPLOAD};
use crate::theme::rune::Icon;
use crate::theme::rune_kit::glyphs as kit;

const KINDS: [&Icon; 8] = [
    &kit::FILE_TEXT,
    &SHEET,
    &DECK,
    &kit::FILE_CODE,
    &PDF,
    &kit::FILE_IMAGE,
    &kit::FOLDER,
    &kit::FILE,
];

#[test]
fn every_kind_of_file_has_a_glyph_of_its_own() {
    for (at, one) in KINDS.iter().enumerate() {
        for other in &KINDS[at + 1..] {
            assert_ne!(one.name, other.name);
            assert_ne!(one.body, other.body, "{} draws as {}", one.name, other.name);
        }
    }
}

#[test]
fn download_and_trash_are_drawn_apart_from_upload() {
    for (one, other) in [(&DOWNLOAD, &UPLOAD), (&TRASH, &DOWNLOAD), (&TRASH, &UPLOAD)] {
        assert_ne!(one.name, other.name);
        assert_ne!(one.body, other.body);
    }
}

#[test]
fn the_new_glyphs_sit_on_the_kit_grid_in_its_ink() {
    for glyph in [&PDF, &DOWNLOAD] {
        assert!((glyph.view - 16.0).abs() < f32::EPSILON);
        assert!(glyph.name.starts_with("sp-"));
        assert!(glyph.body.contains("currentColor"));
        assert!(!glyph.body.contains("fill=\"#"));
    }
}
