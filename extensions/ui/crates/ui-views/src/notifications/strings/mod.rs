//! Every word the inbox and its toasts show, one table per language, so the
//! view bodies hold none.

use systemprompt_ui_components::locale::{Catalogue, Locale, Plural};
use systemprompt_ui_sections::notifications::model::NoticeDay;
use systemprompt_ui_sections::notifications::{Actor, ArrivalSummary, NoticeKind, NoticeSource};

mod en;
mod es;
mod fr;
mod nl;

systemprompt_ui_components::catalogue_keys! {
    pub(crate) enum NoticeWords {
        Inbox,
        Summary,
        List,
        MarkAll,
        More,
        Empty,
        Unavailable,
        Retry,
        Toasts,
        Open,
        UnreadRow,
        AllRead,
        UnreadOne,
        UnreadOther,
        UnreadCappedOne,
        UnreadCappedOther,
        Today,
        Yesterday,
        PreviousWeek,
        PreviousMonth,
        Older,
        Marking,
        MarkRefused,
        ActionFailed,
        PushAsk,
        PushAllow,
        PushDenied,
        PushSettings,
        PushUnavailable,
        PushReady,
        PushRegister,
        PushRegistering,
        PushRevoke,
        PushRevoked,
        PushFailed,
        PushRefused,
        PushRegistered,
        Opening,
        OpenUnknown,
        OpenFailed,
        OpenUnavailable,
        BackToInbox,
        NotStated,
        Closed,
        CmdOpen,
        CmdRead,
        CmdAll,
        CmdRefresh,
        CmdMore,
        CmdAsk,
        CmdAllowPush,
        CmdOsPush,
        CmdRegisterPush,
        CmdRevokePush,
        CmdRetryMark,
        CmdRetryOpening,
        CmdOpenReference,
        PushAskTitle,
        PushDeniedTitle,
        PushFailedTitle,
        EmptyTitle,
        EmptyNext,
        Loading,
        StaleSince,
        Refresh,
        NotHere,
        UnreadMark,
        RowSaid,
        Detail,
        Received,
        FilterLabel,
        FilterAll,
        FilterUnread,
        Sources,
        SourceDrive,
        SourceMessages,
        SourceScheduled,
        SourceCrm,
        SourceBrain,
        SourceSystem,
        GroupShared,
        GroupMentioned,
        GroupPublished,
        GroupIssueReported,
        GroupIssueChanged,
        GroupOther,
        GroupUnread,
        MarkGroup,
        Expand,
        Collapse,
        HideRead,
        Counts,
        NoMatchTitle,
        NoMatchNext,
        AllHiddenTitle,
        AllHiddenNext,
        ByAgent,
        SummaryMany,
    }
}

impl Catalogue for NoticeWords {
    fn text(self, locale: Locale) -> &'static str {
        match locale {
            Locale::En => en::text(self),
            Locale::Es => es::text(self),
            Locale::Fr => fr::text(self),
            Locale::Nl => nl::text(self),
        }
    }
}

pub const NOT_STATED: &str = en::text(NoticeWords::NotStated);

#[must_use]
pub(crate) fn word(locale: Locale, key: NoticeWords) -> &'static str {
    key.text(locale)
}

#[must_use]
pub(crate) fn unread(locale: Locale, n: u64, capped: bool) -> String {
    let plural = if capped {
        Plural::new(NoticeWords::UnreadCappedOne, NoticeWords::UnreadCappedOther)
    } else {
        Plural::new(NoticeWords::UnreadOne, NoticeWords::UnreadOther)
    };
    if n == 0 {
        word(locale, NoticeWords::AllRead).to_owned()
    } else {
        plural.say(locale, n, &[])
    }
}

#[must_use]
pub(crate) const fn day(bucket: NoticeDay) -> NoticeWords {
    match bucket {
        NoticeDay::Today => NoticeWords::Today,
        NoticeDay::Yesterday => NoticeWords::Yesterday,
        NoticeDay::PreviousWeek => NoticeWords::PreviousWeek,
        NoticeDay::PreviousMonth => NoticeWords::PreviousMonth,
        NoticeDay::Older => NoticeWords::Older,
    }
}

#[must_use]
pub(crate) fn row_label(locale: Locale, title: &str, unread: bool) -> String {
    if unread {
        NoticeWords::UnreadRow.say(locale, &[("title", title)])
    } else {
        title.to_owned()
    }
}

// Why: the title of the toast a press on a destination the instance does
// not offer raises, naming the destination.
#[must_use]
pub fn closed(destination: &str) -> String {
    closed_in(Locale::En, destination)
}

#[must_use]
pub fn closed_in(locale: Locale, destination: &str) -> String {
    NoticeWords::Closed.say(locale, &[("destination", destination)])
}

#[must_use]
pub(crate) fn push_registered(locale: Locale, provider: &str, when: &str) -> String {
    NoticeWords::PushRegistered.say(locale, &[("provider", provider), ("when", when)])
}

#[must_use]
pub(crate) fn open_unavailable(locale: Locale, destination: &str) -> String {
    NoticeWords::OpenUnavailable.say(locale, &[("destination", destination)])
}

#[must_use]
pub(crate) fn with_cause(locale: Locale, key: NoticeWords, cause: &str) -> String {
    key.say(locale, &[("cause", cause)])
}

#[must_use]
pub(crate) const fn source(source: NoticeSource) -> NoticeWords {
    match source {
        NoticeSource::Drive => NoticeWords::SourceDrive,
        NoticeSource::Messages => NoticeWords::SourceMessages,
        NoticeSource::Scheduled => NoticeWords::SourceScheduled,
        NoticeSource::Crm => NoticeWords::SourceCrm,
        NoticeSource::Brain => NoticeWords::SourceBrain,
        NoticeSource::System => NoticeWords::SourceSystem,
    }
}

#[must_use]
pub(crate) fn actor_name(locale: Locale, actor: &Actor) -> String {
    if actor.agent {
        NoticeWords::ByAgent.say(locale, &[("actor", actor.name.as_str())])
    } else {
        actor.name.clone()
    }
}

#[must_use]
pub(crate) fn group_sentence(
    locale: Locale,
    actor: &Actor,
    kind: NoticeKind,
    count: u64,
) -> String {
    let key = match kind {
        NoticeKind::Shared => NoticeWords::GroupShared,
        NoticeKind::Mentioned => NoticeWords::GroupMentioned,
        NoticeKind::Published => NoticeWords::GroupPublished,
        NoticeKind::IssueReported => NoticeWords::GroupIssueReported,
        NoticeKind::IssueChanged => NoticeWords::GroupIssueChanged,
        NoticeKind::Other => NoticeWords::GroupOther,
    };
    let (name, count) = (actor_name(locale, actor), count.to_string());
    key.say(
        locale,
        &[("actor", name.as_str()), ("count", count.as_str())],
    )
}

#[must_use]
pub(crate) fn counted(locale: Locale, key: NoticeWords, count: u64) -> String {
    key.say(locale, &[("count", count.to_string().as_str())])
}

#[must_use]
pub(crate) fn counts(locale: Locale, unread: u64, total: usize) -> String {
    let (unread, total) = (unread.to_string(), total.to_string());
    NoticeWords::Counts.say(
        locale,
        &[("unread", unread.as_str()), ("total", total.as_str())],
    )
}

#[must_use]
pub fn summary_title(locale: Locale, summary: &ArrivalSummary) -> String {
    match (&summary.actor, summary.kind) {
        (Some(actor), Some(kind)) => group_sentence(locale, actor, kind, summary.count),
        _ => counted(locale, NoticeWords::SummaryMany, summary.count),
    }
}

#[cfg(test)]
#[path = "words_tests.rs"]
mod tests;
