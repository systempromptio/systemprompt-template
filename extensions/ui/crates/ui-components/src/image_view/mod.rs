//! An image view: a framed picture with its alt text and a caption.
//!
//! The frame keeps the picture's aspect ratio, so the block does not move
//! when the picture arrives. The state says what is in the frame: a
//! placeholder while loading, the picture, a failure, or that this host does
//! not draw images.
//!
//! Rune can draw decoded pixels, but the state carries only the picture's
//! size, so a ready picture draws its alt text in the frame. Drawing the
//! pixels waits on a state that carries them.

mod strings;
mod view;

#[cfg(test)]
mod tests;
#[cfg(test)]
mod view_tests;

// Why: the frame of a picture whose size is not known.
const DEFAULT_RATIO: f32 = 16.0 / 9.0;
const NARROWEST: f32 = 0.25;
const WIDEST: f32 = 4.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImageState {
    Loading,
    Ready { width: u32, height: u32 },
    Failed,
    Withheld,
}

#[derive(Debug)]
pub struct ImageView {
    pub key: String,
    pub alt: String,
    pub caption: Option<String>,
    pub state: ImageState,
}

impl ImageView {
    pub fn new(key: impl Into<String>, alt: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            alt: alt.into(),
            caption: None,
            state: ImageState::Loading,
        }
    }

    #[must_use]
    pub fn caption(mut self, caption: impl Into<String>) -> Self {
        self.caption = Some(caption.into());
        self
    }

    #[must_use]
    pub const fn state(mut self, state: ImageState) -> Self {
        self.state = state;
        self
    }

    // Why: width over height, held between a tall strip and a wide one so a
    // very thin picture cannot make a frame no one can see.
    #[must_use]
    pub fn ratio(state: ImageState) -> f32 {
        match state {
            ImageState::Ready { width, height } if width > 0 && height > 0 => {
                (width as f32 / height as f32).clamp(NARROWEST, WIDEST)
            },
            _ => DEFAULT_RATIO,
        }
    }
}
