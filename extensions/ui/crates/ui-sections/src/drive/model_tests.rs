//! Tests for how a drive document is classed and read by its file kind.

use super::model::{DocKind, Reading};

#[test]
fn every_text_like_extension_reads_as_text() {
    for format in ["svg", "png", "jpg", "jpeg", "gif", "webp"] {
        assert_eq!(DocKind::of(format, ""), DocKind::Image, "{format}");
    }
    for format in ["py", "json", "yaml", "yml", "toml", "html", "txt", "rs"] {
        assert_eq!(DocKind::of(format, ""), DocKind::Text, "{format}");
    }
    assert_eq!(DocKind::of("", "image/svg+xml"), DocKind::Image);
    assert_eq!(DocKind::of("", "application/json"), DocKind::Text);
    assert_eq!(DocKind::of("", "application/ld+json"), DocKind::Text);
    assert_eq!(
        DocKind::of("", "text/x-python; charset=utf-8"),
        DocKind::Text
    );
}

#[test]
fn google_workspace_types_read_as_their_office_kinds() {
    let of = |mime: &str| DocKind::of("", mime);
    assert_eq!(of("application/vnd.google-apps.document"), DocKind::Word);
    assert_eq!(
        of("application/vnd.google-apps.spreadsheet"),
        DocKind::Sheet
    );
    assert_eq!(
        of("application/vnd.google-apps.presentation"),
        DocKind::Slides
    );
}

#[test]
fn only_pictures_and_pdfs_are_unreadable_and_an_unknown_file_is_tried_as_text() {
    assert_eq!(DocKind::Other.reading(), Reading::Text);
    assert_eq!(DocKind::Pdf.reading(), Reading::Unreadable);
    assert_eq!(DocKind::Image.reading(), Reading::Unreadable);
    assert_eq!(DocKind::Word.reading(), Reading::Page);
    assert_eq!(DocKind::of("", "application/octet-stream"), DocKind::Other);
}
