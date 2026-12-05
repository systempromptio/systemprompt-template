//! The frame's ratio: the picture's own, held between the strips, and a
//! default when the size is not known.

use super::{DEFAULT_RATIO, ImageState, ImageView};

#[test]
fn a_ready_picture_keeps_its_own_ratio() {
    let ratio = ImageView::ratio(ImageState::Ready {
        width: 1600,
        height: 900,
    });
    assert!((ratio - 16.0 / 9.0).abs() < 1e-5);
}

#[test]
fn a_picture_with_no_size_takes_the_default() {
    for state in [
        ImageState::Loading,
        ImageState::Failed,
        ImageState::Withheld,
        ImageState::Ready {
            width: 0,
            height: 10,
        },
        ImageState::Ready {
            width: 10,
            height: 0,
        },
    ] {
        assert!(
            (ImageView::ratio(state) - DEFAULT_RATIO).abs() < 1e-5,
            "{state:?}"
        );
    }
}

#[test]
fn a_thin_picture_is_held_between_the_strips() {
    let tall = ImageView::ratio(ImageState::Ready {
        width: 1,
        height: 1000,
    });
    let wide = ImageView::ratio(ImageState::Ready {
        width: 1000,
        height: 1,
    });
    assert!((tall - 0.25).abs() < 1e-6);
    assert!((wide - 4.0).abs() < 1e-6);
}

#[test]
fn the_builders_set_caption_and_state() {
    let view = ImageView::new("i", "A chart")
        .caption("Figure 1")
        .state(ImageState::Failed);
    assert_eq!(view.caption.as_deref(), Some("Figure 1"));
    assert_eq!(view.state, ImageState::Failed);
}
