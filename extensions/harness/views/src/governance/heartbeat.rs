//! The heartbeat line of the Governance page: online, failing, paused, waiting
//! for the first report, or a version the instance does not accept with the
//! minimum it asks for.
//!
//! The heartbeat starts `Paused` and learns who is signed in only on its next
//! tick, so the line reads the accounts for that: paused means nobody is signed
//! in, and a signed-in device whose heartbeat has not reported yet is waiting.

use systemprompt_harness::sync::HeartbeatState;
use systemprompt_harness_shared::Tone;
use systemprompt_models::bridge::instance::WindowStatus;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unsupported {
    TooOld,
    TooNew,
    Refused,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HeartbeatLine {
    Unavailable,
    Paused,
    Waiting,
    Online,
    Failing,
    Unsupported {
        minimum: String,
        reason: Unsupported,
    },
}

impl HeartbeatLine {
    pub const fn tone(&self) -> Tone {
        match self {
            Self::Unavailable | Self::Paused | Self::Waiting => Tone::Neutral,
            Self::Online => Tone::Success,
            Self::Failing => Tone::Warning,
            Self::Unsupported { .. } => Tone::Danger,
        }
    }
}

pub fn heartbeat_line(state: Option<&HeartbeatState>, signed_in: bool) -> HeartbeatLine {
    let Some(state) = state else {
        return HeartbeatLine::Unavailable;
    };
    if !signed_in {
        return HeartbeatLine::Paused;
    }
    match state {
        HeartbeatState::Paused => HeartbeatLine::Waiting,
        HeartbeatState::Online => HeartbeatLine::Online,
        HeartbeatState::Failing => HeartbeatLine::Failing,
        HeartbeatState::Unsupported {
            min_bridge_version,
            window,
        } => HeartbeatLine::Unsupported {
            minimum: min_bridge_version.clone(),
            reason: match window {
                Some(WindowStatus::Below) => Unsupported::TooOld,
                Some(WindowStatus::Above) => Unsupported::TooNew,
                Some(WindowStatus::Within | WindowStatus::Unknown) | None => Unsupported::Refused,
            },
        },
    }
}
