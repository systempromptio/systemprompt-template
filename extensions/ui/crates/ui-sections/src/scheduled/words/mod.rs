//! Every sentence the Scheduled section itself says, one table per language:
//! the failures it names, the notices it raises over a change that did not
//! go through, and what a host cannot serve yet.

use systemprompt_ui_components::locale::{Catalogue, Locale};

mod en;
mod es;
mod fr;
mod nl;

systemprompt_ui_components::catalogue_keys! {
    /// A sentence the Scheduled section says.
    pub enum ScheduledSay {
        NotChanged,
        NotRun,
        CredentialNotChanged,
        Unreachable,
        Detached,
        Store,
        Gone,
        Cloud,
        LocalRun,
        GrantKind,
        Reserved,
        OtherKind,
        Taken,
        Rejected,
        Invalid,
        CronCount,
        CronMinute,
        CronHour,
        CronDay,
        CronMonth,
        CronWeekday,
        CronNever,
        Zone,
        Copy,
        NotOpened,
        WithheldHere,
        CanEdit,
        CanDelete,
        CanDuplicate,
        CanMove,
        CanCredentials,
        CanRuns,
        CanZone,
        CanUnscheduled,
        CanModel,
        CanIo,
        CanStartPaused,
        CanChat,
        InstanceSignIn,
        InstanceForbidden,
        InstancePolicy,
        InstanceGone,
        InstanceLimit,
        InstanceTooOld,
        InstanceNetwork,
        InstanceStatus,
        InstanceAnswer,
    }
}

impl Catalogue for ScheduledSay {
    fn text(self, locale: Locale) -> &'static str {
        match locale {
            Locale::En => en::text(self),
            Locale::Es => es::text(self),
            Locale::Fr => fr::text(self),
            Locale::Nl => nl::text(self),
        }
    }
}
