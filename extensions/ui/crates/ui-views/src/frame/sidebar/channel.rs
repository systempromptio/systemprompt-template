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
    // Why: the brand's channel key as the build names it; the internal
    // track and any key this build does not know read as the release.
    #[must_use]
    pub fn from_key(key: &str) -> Self {
        match key {
            "canary" => Self::Canary,
            "dev" => Self::Dev,
            _ => Self::Release,
        }
    }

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
    let inputs = match step % PREVIEW_STEPS {
        0 => PillInputs {
            account: Some((PillTone::Warning, FootWords::SignInAgain.text(locale))),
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

pub const PREVIEW_STEPS: usize = 5;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PreviewStep {
    Show(usize),
    Done,
    Withheld(&'static str),
}

// Why: the palette's Preview status walks every state once, then gives the
// pill back to the real status; a release build says why it has none.
#[must_use]
pub fn preview_next(track: ReleaseTrack, current: Option<usize>, locale: Locale) -> PreviewStep {
    if track == ReleaseTrack::Release {
        return PreviewStep::Withheld(FootWords::PreviewWithheld.text(locale));
    }
    match current.map_or(0, |n| n + 1) {
        n if n < PREVIEW_STEPS => PreviewStep::Show(n),
        _ => PreviewStep::Done,
    }
}

// Why: the toast each step raises: the state now shown, or the real
// status back once the walk ends.
#[must_use]
pub fn preview_words(step: Option<usize>, locale: Locale) -> String {
    let Some(step) = step else {
        return FootWords::PreviewOff.text(locale).to_owned();
    };
    let name = match step % PREVIEW_STEPS {
        0 => FootWords::StateAccount,
        1 => FootWords::StateInstall,
        2 => FootWords::StateDownloading,
        3 => FootWords::StateConnected,
        _ => FootWords::StateQuiet,
    };
    FootWords::PreviewNow.say(locale, &[("name", name.text(locale))])
}

#[must_use]
pub fn preview_command(locale: Locale) -> &'static str {
    FootWords::PreviewCommand.text(locale)
}

#[must_use]
pub fn preview_simulated(locale: Locale) -> &'static str {
    FootWords::PreviewSimulated.text(locale)
}
