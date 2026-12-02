//! The Drive browser's thumbnails, decoded once and kept by document and
//! revision; a placeholder or bytes this build cannot decode keep no image.

use systemprompt_drive::client::DriveThumbnail;
use systemprompt_ui_views::components::theme::rune::Pixels;

// Why: the thumbnails kept at once; the oldest goes first.
const KEPT: usize = 256;

/// A thumbnail's document and the revision it was drawn from.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ThumbKey {
    pub document: String,
    pub revision: String,
}

/// The decoded thumbnails, oldest first.
#[derive(Clone, Debug, Default)]
pub struct Thumbs {
    kept: Vec<(ThumbKey, Option<Pixels>)>,
}

#[must_use]
pub fn decode(bytes: &[u8]) -> Option<(u32, u32, Vec<u8>)> {
    let image = image::load_from_memory(bytes).ok()?.into_rgba8();
    let (width, height) = image.dimensions();
    Some((width, height, image.into_raw()))
}

impl Thumbs {
    // Why: whether the slot should ask the Drive for this one.
    #[must_use]
    pub fn wanted(&self, key: &ThumbKey) -> bool {
        !self.kept.iter().any(|(k, _)| k == key)
    }

    #[must_use]
    pub fn image(&self, key: &ThumbKey) -> Option<&Pixels> {
        self.kept
            .iter()
            .find(|(k, _)| k == key)
            .and_then(|(_, image)| image.as_ref())
    }

    pub fn answered(&mut self, key: ThumbKey, thumb: &DriveThumbnail) -> Option<Pixels> {
        let image = match thumb {
            DriveThumbnail::Image { bytes, .. } => decode(bytes).map(|(w, h, rgba)| {
                let pixels = Pixels::new();
                pixels.set(w, h, rgba);
                pixels
            }),
            DriveThumbnail::Placeholder { .. } => None,
        };
        self.kept.retain(|(k, _)| *k != key);
        if self.kept.len() == KEPT {
            self.kept.remove(0);
        }
        self.kept.push((key, image.clone()));
        image
    }
}
