//! What a finished run tells the person, and which run entering a task
//! opens: the newest run not yet looked at, else the one last read, else the
//! newest.

use systemprompt_ui_components::locale::{Catalogue, Locale};

use super::words::RunViewWords as W;
use super::{ScheduledRunRow, ScheduledRunState};
use crate::transcript::RowRef;

/// When a task's runs tell the person they ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum RunNotify {
    Failures,
    #[default]
    Every,
    Never,
}

impl RunNotify {
    #[must_use]
    pub const fn tells(self, state: ScheduledRunState) -> bool {
        use ScheduledRunState as S;
        let failed = matches!(state, S::Failed | S::Blocked | S::Missed);
        let finished = matches!(state, S::Done | S::Late);
        match self {
            Self::Never => false,
            Self::Failures => failed,
            Self::Every => failed || finished,
        }
    }
}

/// One ended run as a notice: the run it opens and its words.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunNews {
    pub run: RowRef,
    pub title: String,
    pub description: String,
    pub open: String,
    pub failed: bool,
}

#[must_use]
pub fn run_news(row: &ScheduledRunRow, notify: RunNotify, locale: Locale) -> Option<RunNews> {
    if !notify.tells(row.state) {
        return None;
    }
    let failed = !matches!(row.state, ScheduledRunState::Done | ScheduledRunState::Late);
    let title = if failed {
        W::NoticeFailed
    } else {
        W::NoticeFinished
    };
    let description = row.routine.as_deref().map_or_else(
        || row.title.clone(),
        |routine| W::NoticeOf.say(locale, &[("routine", routine), ("run", row.title.as_str())]),
    );
    Some(RunNews {
        run: row.key.clone(),
        title: title.text(locale).to_owned(),
        description,
        open: W::NoticeOpen.text(locale).to_owned(),
        failed,
    })
}

/// One run as entering its task weighs it: when it began, in milliseconds,
/// and whether it is unread.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunEntry {
    pub key: RowRef,
    pub at: Option<i64>,
    pub unread: bool,
}

// Why: DynWork's entry rule: the newest unread run, else the run the person
// last read when it is still there, else the newest.
#[must_use]
pub fn entry_run(entries: &[RunEntry], remembered: Option<&RowRef>) -> Option<RowRef> {
    let newest = |unread: bool| {
        entries
            .iter()
            .filter(|e| !unread || e.unread)
            .max_by_key(|e| e.at)
            .map(|e| e.key.clone())
    };
    newest(true)
        .or_else(|| {
            remembered
                .filter(|r| entries.iter().any(|e| &e.key == *r))
                .cloned()
        })
        .or_else(|| newest(false))
}

#[cfg(test)]
mod tests {
    use super::{RunEntry, RunNotify, entry_run};
    use crate::scheduled::runs::ScheduledRunState;
    use crate::transcript::RowRef;

    fn entry(key: &str, at: i64, unread: bool) -> RunEntry {
        RunEntry {
            key: RowRef(key.to_owned()),
            at: Some(at),
            unread,
        }
    }

    #[test]
    fn the_newest_unread_run_is_picked() {
        let entries = [
            entry("old_unread", 1, true),
            entry("newest_read", 9, false),
            entry("new_unread", 5, true),
        ];
        let remembered = RowRef("newest_read".to_owned());
        assert_eq!(
            entry_run(&entries, Some(&remembered)),
            Some(RowRef("new_unread".to_owned()))
        );
    }

    #[test]
    fn with_none_unread_the_remembered_run_then_the_newest_is_picked() {
        let entries = [entry("a", 1, false), entry("b", 2, false)];
        let a = RowRef("a".to_owned());
        assert_eq!(entry_run(&entries, Some(&a)), Some(a));
        let gone = RowRef("gone".to_owned());
        assert_eq!(
            entry_run(&entries, Some(&gone)),
            Some(RowRef("b".to_owned()))
        );
        assert_eq!(entry_run(&[], None), None);
    }

    #[test]
    fn the_default_tells_of_failures_and_finishes_but_not_a_stop() {
        let every = RunNotify::default();
        assert!(every.tells(ScheduledRunState::Done));
        assert!(every.tells(ScheduledRunState::Failed));
        assert!(!every.tells(ScheduledRunState::Cancelled));
        assert!(!every.tells(ScheduledRunState::Running));
        assert!(!RunNotify::Failures.tells(ScheduledRunState::Done));
        assert!(!RunNotify::Never.tells(ScheduledRunState::Failed));
    }
}
