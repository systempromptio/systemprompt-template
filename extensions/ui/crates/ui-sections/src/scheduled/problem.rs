//! Why a Scheduled request did not go through, as the page names it.

use systemprompt_ui_components::locale::{Catalogue, Locale};

use super::words::ScheduledSay;

/// Something a host may not be able to serve yet.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ScheduledCapability {
    Edit,
    Delete,
    Duplicate,
    MoveHere,
    Credentials,
    Runs,
    TimeZone,
    Unscheduled,
    Model,
    Io,
    StartPaused,
    Chat,
}

impl ScheduledCapability {
    #[must_use]
    pub const fn words(self) -> ScheduledSay {
        match self {
            Self::Edit => ScheduledSay::CanEdit,
            Self::Delete => ScheduledSay::CanDelete,
            Self::Duplicate => ScheduledSay::CanDuplicate,
            Self::MoveHere => ScheduledSay::CanMove,
            Self::Credentials => ScheduledSay::CanCredentials,
            Self::Runs => ScheduledSay::CanRuns,
            Self::TimeZone => ScheduledSay::CanZone,
            Self::Unscheduled => ScheduledSay::CanUnscheduled,
            Self::Model => ScheduledSay::CanModel,
            Self::Io => ScheduledSay::CanIo,
            Self::StartPaused => ScheduledSay::CanStartPaused,
            Self::Chat => ScheduledSay::CanChat,
        }
    }
}

/// What the host's reading of a schedule found wrong with it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ScheduleFault {
    Count,
    Minute,
    Hour,
    Day,
    Month,
    Weekday,
    Never,
    Zone,
}

/// Why the instance a host reaches over the network did not carry a request
/// out, as that host's client names it; `Answer` holds the status of an
/// answer the client could not read, when there was one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum InstanceFault {
    SignIn,
    Forbidden,
    Policy,
    Gone,
    Limit,
    TooOld,
    Network,
    Answer(Option<u16>),
}

impl InstanceFault {
    #[must_use]
    pub const fn words(self) -> ScheduledSay {
        match self {
            Self::SignIn => ScheduledSay::InstanceSignIn,
            Self::Forbidden => ScheduledSay::InstanceForbidden,
            Self::Policy => ScheduledSay::InstancePolicy,
            Self::Gone => ScheduledSay::InstanceGone,
            Self::Limit => ScheduledSay::InstanceLimit,
            Self::TooOld => ScheduledSay::InstanceTooOld,
            Self::Network => ScheduledSay::InstanceNetwork,
            Self::Answer(Some(_)) => ScheduledSay::InstanceStatus,
            Self::Answer(None) => ScheduledSay::InstanceAnswer,
        }
    }
}

/// Why a Scheduled request did not go through.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum ScheduledProblem {
    #[error("this host does not serve {capability:?} yet")]
    Withheld { capability: ScheduledCapability },
    #[error("no applied instance reaches routines")]
    Unreachable,
    #[error("the routines store is not attached")]
    Detached,
    #[error("the routines store could not be written")]
    Store,
    #[error("the routine is not in the store")]
    Gone,
    #[error("the farm did not answer")]
    Cloud,
    #[error("a local routine cannot be run on demand yet")]
    LocalRun,
    #[error("this kind of credential is granted from the form")]
    GrantKind,
    #[error("the credential name is reserved")]
    Reserved,
    #[error("a credential of this name is of another kind")]
    OtherKind,
    #[error("a credential of this name exists")]
    Taken,
    #[error("the farm rejected the credential")]
    Rejected,
    #[error("the credential is not valid")]
    Invalid,
    #[error("the schedule cannot be read: {0:?}")]
    Schedule(ScheduleFault),
    #[error("the instance did not carry the request out: {0:?}")]
    Instance(InstanceFault),
}

impl ScheduledProblem {
    #[must_use]
    pub const fn words(self) -> ScheduledSay {
        match self {
            Self::Withheld { .. } => ScheduledSay::WithheldHere,
            Self::Unreachable => ScheduledSay::Unreachable,
            Self::Detached => ScheduledSay::Detached,
            Self::Store => ScheduledSay::Store,
            Self::Gone => ScheduledSay::Gone,
            Self::Cloud => ScheduledSay::Cloud,
            Self::LocalRun => ScheduledSay::LocalRun,
            Self::GrantKind => ScheduledSay::GrantKind,
            Self::Reserved => ScheduledSay::Reserved,
            Self::OtherKind => ScheduledSay::OtherKind,
            Self::Taken => ScheduledSay::Taken,
            Self::Rejected => ScheduledSay::Rejected,
            Self::Invalid => ScheduledSay::Invalid,
            Self::Schedule(fault) => match fault {
                ScheduleFault::Count => ScheduledSay::CronCount,
                ScheduleFault::Minute => ScheduledSay::CronMinute,
                ScheduleFault::Hour => ScheduledSay::CronHour,
                ScheduleFault::Day => ScheduledSay::CronDay,
                ScheduleFault::Month => ScheduledSay::CronMonth,
                ScheduleFault::Weekday => ScheduledSay::CronWeekday,
                ScheduleFault::Never => ScheduledSay::CronNever,
                ScheduleFault::Zone => ScheduledSay::Zone,
            },
            Self::Instance(fault) => fault.words(),
        }
    }

    // Why: the reason as the page states it; a withheld capability is named,
    // and so is the status of an answer the host's client could not read.
    #[must_use]
    pub fn text(self, locale: Locale) -> String {
        match self {
            Self::Withheld { capability } => {
                ScheduledSay::WithheldHere.say(locale, &[("what", capability.words().text(locale))])
            },
            Self::Instance(InstanceFault::Answer(Some(status))) => {
                ScheduledSay::InstanceStatus.say(locale, &[("status", &status.to_string())])
            },
            other => other.words().text(locale).to_owned(),
        }
    }
}

/// What a notice is about: the change that did not go through.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ScheduledNoticeTitle {
    NotChanged,
    NotRun,
    CredentialNotChanged,
    NotOpened,
}

impl ScheduledNoticeTitle {
    #[must_use]
    pub const fn words(self) -> ScheduledSay {
        match self {
            Self::NotChanged => ScheduledSay::NotChanged,
            Self::NotRun => ScheduledSay::NotRun,
            Self::CredentialNotChanged => ScheduledSay::CredentialNotChanged,
            Self::NotOpened => ScheduledSay::NotOpened,
        }
    }
}

/// A change that did not go through, for the host to show: a toast on the
/// desktop, a banner on the phone.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScheduledNotice {
    pub title: ScheduledNoticeTitle,
    pub problem: ScheduledProblem,
}
