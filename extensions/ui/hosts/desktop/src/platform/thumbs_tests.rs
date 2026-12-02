//! Thumbnails decoded from PNG bytes, kept by revision, placeholders kept
//! empty.

use std::io::Cursor;

use image::{ImageFormat, RgbaImage};
use systemprompt_drive::client::DriveThumbnail;
use systemprompt_models::documents::client::ThumbnailSize;

use super::thumbs::{ThumbKey, Thumbs, decode};

fn png() -> Vec<u8> {
    let mut out = Cursor::new(Vec::new());
    let written = RgbaImage::new(3, 2).write_to(&mut out, ImageFormat::Png);
    assert!(written.is_ok());
    out.into_inner()
}

fn key(revision: &str) -> ThumbKey {
    ThumbKey {
        document: "doc".to_owned(),
        revision: revision.to_owned(),
    }
}

fn image(bytes: Vec<u8>) -> DriveThumbnail {
    DriveThumbnail::Image {
        bytes,
        content_type: Some("image/png".to_owned()),
        tag: None,
        size: ThumbnailSize::default(),
    }
}

#[test]
fn png_bytes_decode_to_rgba() {
    assert_eq!(
        decode(&png()).map(|(w, h, rgba)| (w, h, rgba.len())),
        Some((3, 2, 24))
    );
    assert_eq!(decode(b"nope"), None);
}

#[test]
fn a_thumbnail_is_kept_by_document_and_revision() {
    let mut thumbs = Thumbs::default();
    assert!(thumbs.wanted(&key("r1")));
    assert!(thumbs.answered(key("r1"), &image(png())).is_some());
    assert!(!thumbs.wanted(&key("r1")));
    assert!(thumbs.image(&key("r1")).is_some());
    assert!(thumbs.wanted(&key("r2")));
    assert!(
        thumbs
            .answered(key("r2"), &image(b"bad".to_vec()))
            .is_none()
    );
    assert!(
        !thumbs.wanted(&key("r2")),
        "an undecodable one is not asked for again"
    );
    assert!(thumbs.image(&key("r2")).is_none());
}
