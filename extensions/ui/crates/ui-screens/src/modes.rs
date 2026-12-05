//! The execution mode picker: every mode with whether it can be started
//! here, and why not when it cannot. Built from the instance's mode report,
//! so a mode the report omits is never offered.
//!
//! Copyright (c) systemprompt.io — Business Source License 1.1.
//! See <https://systemprompt.io> for licensing details.

use systemprompt::models::sessions::{ExecutionMode, ModeAvailability, ModeOffer, ModeUnavailable};

use systemprompt::screens::states::{ScreenState, ScreenStates};

/// One mode as the picker draws it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ModeChoice {
    pub mode: ExecutionMode,
    pub availability: ModeAvailability,
    pub current: bool,
}

impl ModeChoice {
    #[must_use]
    pub const fn unavailable(&self) -> Option<ModeUnavailable> {
        match self.availability {
            ModeAvailability::Available => None,
            ModeAvailability::Unavailable { reason } => Some(reason),
        }
    }
}

/// The picker: `Loading` until the instance's report is read, then each mode
/// in the order the report gives them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ModePicker {
    Loading,
    Ready(Vec<ModeChoice>),
}

impl ModePicker {
    #[must_use]
    pub fn new(offers: &[ModeOffer], current: Option<ExecutionMode>) -> Self {
        Self::Ready(
            offers
                .iter()
                .map(|offer| ModeChoice {
                    mode: offer.mode,
                    availability: offer.availability,
                    current: current == Some(offer.mode),
                })
                .collect(),
        )
    }

    #[must_use]
    pub fn choice(&self, mode: ExecutionMode) -> Option<&ModeChoice> {
        match self {
            Self::Loading => None,
            Self::Ready(choices) => choices.iter().find(|choice| choice.mode == mode),
        }
    }
}

impl ScreenStates for ModePicker {
    const STATES: &'static [ScreenState] = &[
        ScreenState::Loading,
        ScreenState::Empty,
        ScreenState::Partial,
        ScreenState::Denied,
        ScreenState::Ready,
    ];

    fn screen_state(&self) -> ScreenState {
        match self {
            Self::Loading => ScreenState::Loading,
            Self::Ready(choices) if choices.is_empty() => ScreenState::Empty,
            Self::Ready(choices) => {
                let open = choices
                    .iter()
                    .filter(|choice| choice.availability.is_available())
                    .count();
                if open == 0 {
                    ScreenState::Denied
                } else if open < choices.len() {
                    ScreenState::Partial
                } else {
                    ScreenState::Ready
                }
            },
        }
    }
}
