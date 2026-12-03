//! Every word the inbox and its toasts show, one table per language, so the
//! view bodies hold none.

use systemprompt_ui_components::locale::{Catalogue, Locale, Plural};
use systemprompt_ui_sections::notifications::model::NoticeDay;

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

#[cfg(test)]
mod tests {
    use systemprompt_ui_components::locale::Locale;
    use systemprompt_ui_components::locale::parity::assert_parity;

    use super::{NoticeWords, unread};

    #[test]
    fn every_language_answers_every_key_with_the_same_placeholders() {
        assert_parity::<NoticeWords>();
    }

    #[test]
    fn the_unread_count_takes_each_language_plural() {
        assert_eq!(unread(Locale::En, 3, false), "3 unread");
        assert_eq!(unread(Locale::En, 9, true), "9+ unread");
        assert_eq!(unread(Locale::Fr, 1, false), "1 non lue");
        assert_eq!(unread(Locale::Fr, 2, false), "2 non lues");
        assert_eq!(unread(Locale::Es, 0, false), "Todo leído");
    }
}
