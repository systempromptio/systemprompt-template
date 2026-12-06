//! What a card is told by the Drive's answers: an image is kept and not
//! asked for again; a placeholder, an error or silence is asked for again
//! later; the agent's write lets a document draw again.

use std::io::Cursor;
use std::time::{Duration, Instant};

use image::{ImageFormat, RgbaImage};
use systemprompt_drive::client::DriveThumbnail;
use systemprompt_models::documents::client::{ThumbnailKind, ThumbnailPlaceholder, ThumbnailSize};

use super::{Card, RETRY_AFTER, ThumbKey, Thumbs};

fn png() -> Vec<u8> {
    let mut out = Cursor::new(Vec::new());
    let written = RgbaImage::new(3, 2).write_to(&mut out, ImageFormat::Png);
    assert!(written.is_ok());
    out.into_inner()
}

fn key(document: &str) -> ThumbKey {
    ThumbKey {
        document: document.to_owned(),
        revision: "r1".to_owned(),
    }
}

fn card(document: &str) -> Card {
    Card {
        key: key(document),
        shown: true,
    }
}

fn image() -> DriveThumbnail {
    DriveThumbnail::Image {
        bytes: png(),
        content_type: Some("image/png".to_owned()),
        tag: None,
        size: ThumbnailSize::default(),
    }
}

fn placeholder() -> DriveThumbnail {
    DriveThumbnail::Placeholder {
        placeholder: ThumbnailPlaceholder {
            kind: ThumbnailKind::Other,
            mime_type: "application/octet-stream".to_owned(),
            size: ThumbnailSize::default(),
        },
        tag: None,
    }
}

#[test]
fn an_image_answer_is_kept_and_its_card_is_not_asked_for_again() {
    let (mut thumbs, now) = (Thumbs::default(), Instant::now());
    let row = [card("a")];
    assert_eq!(thumbs.next_asks(now, &row), vec![key("a")]);
    thumbs.heard(key("a"), Some(&image()), now);
    assert!(thumbs.image(&key("a")).is_some());
    assert_eq!(thumbs.next_asks(now + RETRY_AFTER, &row), Vec::new());
    assert_eq!(thumbs.flying(), 0);
}

#[test]
fn a_placeholder_an_error_and_silence_are_each_asked_for_again_after_the_wait() {
    for answer in [Some(placeholder()), None] {
        let (mut thumbs, now) = (Thumbs::default(), Instant::now());
        let row = [card("a")];
        assert_eq!(thumbs.next_asks(now, &row).len(), 1);
        thumbs.heard(key("a"), answer.as_ref(), now);
        assert!(thumbs.image(&key("a")).is_none());
        assert!(thumbs.next_asks(now, &row).is_empty(), "not at once");
        assert_eq!(thumbs.wake_in(now), Some(RETRY_AFTER));
        let later = now + RETRY_AFTER + Duration::from_millis(1);
        assert_eq!(thumbs.next_asks(later, &row), vec![key("a")]);
    }
}

#[test]
fn the_agents_write_drops_the_picture_and_what_could_not_be_drawn() {
    let (mut thumbs, now) = (Thumbs::default(), Instant::now());
    let row = [card("a"), card("b")];
    assert_eq!(thumbs.next_asks(now, &row).len(), 2);
    thumbs.heard(key("a"), Some(&image()), now);
    thumbs.heard(key("b"), None, now);
    thumbs.forget("a");
    thumbs.forget("b");
    assert!(thumbs.image(&key("a")).is_none());
    assert!(thumbs.wanted(&key("a")));
    assert_eq!(thumbs.next_asks(now, &row), vec![key("a"), key("b")]);
}
