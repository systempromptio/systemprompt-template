//! An image body: the kit's image view, its alt text and caption. A picture
//! held inline is ready; one named by address or by a Drive document is
//! withheld until the host can fetch it.

use systemprompt_ui_components::image_view::{ImageState, ImageView};
use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::El;
use systemprompt_ui_sections::artifact::{Picture, PictureSource};

use super::keys::part_key;

pub(super) fn image(
    t: &Tokens,
    (locale, size): (Locale, SizeClass),
    stem: &str,
    picture: &Picture,
) -> El {
    let mut view =
        ImageView::new(part_key(stem, "image"), picture.alt.clone()).state(state(picture));
    if let Some(caption) = &picture.caption {
        view = view.caption(caption.clone());
    }
    view.build(t, size, locale)
}

#[must_use]
pub(super) fn state(picture: &Picture) -> ImageState {
    match picture.source {
        PictureSource::Inline { .. } => ImageState::Ready {
            width: picture.width.unwrap_or_default(),
            height: picture.height.unwrap_or_default(),
        },
        PictureSource::Document(_) | PictureSource::Url(_) => ImageState::Withheld,
    }
}
