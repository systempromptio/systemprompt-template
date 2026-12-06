//! The release track off the release channel: its tag beside the mark and
//! in the window title, and the status simulator dev and canary builds get.

use crate::frame::status_pill::{Pill, PillInputs, PillTone, UpdateItem, status_pill};
use crate::frame::strings::foot::FootWords;
use systemprompt_ui_components::chip::ChipTone;
use systemprompt_ui_components::locale::{Catalogue, Locale};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReleaseTrack {
    Release,
    Canary,
    Dev,
}

impl ReleaseTrack {
    #[must_use]
    pub fn tag(self, locale: Locale) -> Option<&'static str> {
        match self {
            Self::Release => None,
            Self::Canary => Some(FootWords::Canary.text(locale)),
            Self::Dev => Some(FootWords::Dev.text(locale)),
        }
    }

    #[must_use]
    pub const fn tone(self) -> ChipTone {
        match self {
            Self::Release => ChipTone::Neutral,
            Self::Canary => ChipTone::Warning,
            Self::Dev => ChipTone::Info,
        }
    }
}

// Why: the window title carries "[Canary] title" off the release track,
// never twice when the title already starts with the tag.
#[must_use]
pub fn titled(title: &str, track: ReleaseTrack, locale: Locale) -> String {
    track.tag(locale).map_or_else(
        || title.to_owned(),
        |tag| {
            let mark = format!("[{tag}] ");
            if title.starts_with(&mark) {
                title.to_owned()
            } else {
                format!("{mark}{title}")
            }
        },
    )
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Preview {
    Step(Option<Pill>),
    Withheld(&'static str),
}

// Why: dev and canary builds cycle the pill through its states; a release
// build answers Withheld with the reason.
#[must_use]
pub fn status_preview(track: ReleaseTrack, step: usize, locale: Locale) -> Preview {
    if track == ReleaseTrack::Release {
        return Preview::Withheld(FootWords::PreviewWithheld.text(locale));
    }
    let inputs = match step % 5 {
        0 => PillInputs {
            account: Some((PillTone::Warning, "Sign in again")),
            ..PillInputs::default()
        },
        1 => PillInputs {
            update: Some(UpdateItem::Staged {
                busy: false,
                runnable: true,
            }),
            ..PillInputs::default()
        },
        2 => PillInputs {
            update: Some(UpdateItem::Downloading {
                label: "1.4.0 · 42%",
            }),
            ..PillInputs::default()
        },
        3 => PillInputs {
            signed_in: true,
            healthy: true,
            ..PillInputs::default()
        },
        _ => PillInputs::default(),
    };
    Preview::Step(status_pill(&inputs, locale))
}
