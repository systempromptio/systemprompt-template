//! The inbox as one window or one phone holds it.
//!
//! The feed last read, every mark drawn before the instance has kept it, the
//! last change it refused, the notice opened and where this device's push
//! notifications stand.

use systemprompt_ui_components::locale::{Catalogue, Elapsed, Locale};

use super::group::{self, InboxFilter, NoticeSource};
use super::model::{FeedLoad, InboxModel, Notice, NoticeMark, NotificationOpening, PushBanner};
use super::port::MarkScope;
use super::problem::NoticesProblem;
use super::words::NoticesSay;
use crate::row::RowRef;

/// Where the host's read of the feed stands.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum FeedStanding {
    #[default]
    Connecting,
    Live,
    // Why: the last read failed; `since` is how long ago one answered.
    Failing {
        problem: NoticesProblem,
        since: Option<Elapsed>,
    },
    // Why: no feed will come: the instance serves none, or not to this device.
    Closed(NoticesProblem),
}

/// The feed as the host last read it.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Feed {
    pub notices: Vec<Notice>,
    pub unread: u64,
    // Why: the instance counts no further than `unread`.
    pub capped: bool,
    pub more: bool,
    pub standing: FeedStanding,
}

/// What Retry sends again.
#[derive(Debug, Clone, PartialEq, Eq)]
// Why: lint-ok: core-duplicate what the inbox Retry button resends, not a mobile retry timer
pub enum Retry {
    Mark(MarkScope),
    Older,
}

/// Why an opened notice stays on its own detail.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stay {
    // Why: it is about nothing, so its row is all there is to read.
    Plain,
    // Why: it leads to a page this host does not offer.
    Elsewhere,
}

/// The notice whose detail is shown.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NotificationsOpened {
    pub row: RowRef,
    pub stay: Stay,
}

/// Where this device's push notifications stand.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PushStanding {
    Ask,
    Denied,
    Unavailable,
    Ready,
    Registering,
    Registered {
        provider: String,
        ago: Elapsed,
    },
    Revoked {
        can_register: bool,
    },
    Failed {
        problem: NoticesProblem,
        can_register: bool,
    },
    Refused,
}

impl PushStanding {
    fn banner(&self, locale: Locale) -> PushBanner {
        match self {
            Self::Ask => PushBanner::Ask,
            Self::Denied => PushBanner::Denied,
            Self::Unavailable => PushBanner::Unavailable,
            Self::Ready => PushBanner::Ready,
            Self::Registering => PushBanner::Registering,
            Self::Registered { provider, ago } => PushBanner::Registered {
                provider: provider.clone(),
                ago: *ago,
            },
            Self::Revoked { can_register } => PushBanner::Revoked {
                can_register: *can_register,
            },
            Self::Failed {
                problem,
                can_register,
            } => PushBanner::Failed {
                cause: problem.text(locale),
                can_register: *can_register,
            },
            Self::Refused => PushBanner::Refused,
        }
    }
}

/// The Notifications section.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct NotificationsState {
    pub locale: Locale,
    // Why: `None` until the host's first read answers.
    pub feed: Option<Feed>,
    pub read_failed: Option<NoticesProblem>,
    pub marks: Vec<(RowRef, NoticeMark)>,
    // Why: the last change the host refused, sent again by Retry.
    pub failed: Option<NoticesProblem>,
    pub retry: Option<Retry>,
    pub opening: Option<NotificationsOpened>,
    // Why: `None` where the host has no push, so no line is drawn.
    pub push: Option<PushStanding>,
    pub watching: bool,
    pub filter: InboxFilter,
    pub picked: Vec<NoticeSource>,
    pub expanded: Vec<String>,
    // Why: `None` until the person picks; then read rows hide once nothing
    // is unread.
    pub hide_read: Option<bool>,
}

impl NotificationsState {
    #[must_use]
    pub fn mark(&self, row: &RowRef) -> NoticeMark {
        self.marks
            .iter()
            .find(|(r, _)| r == row)
            .map_or(NoticeMark::Settled, |(_, mark)| *mark)
    }

    pub fn set_mark(&mut self, row: &RowRef, mark: NoticeMark) {
        self.marks.retain(|(r, _)| r != row);
        if mark != NoticeMark::Settled {
            self.marks.push((row.clone(), mark));
        }
    }

    #[must_use]
    pub fn notice(&self, row: &RowRef) -> Option<&Notice> {
        self.feed.as_ref()?.notices.iter().find(|n| &n.id == row)
    }

    #[must_use]
    pub fn notices(&self) -> &[Notice] {
        self.feed.as_ref().map_or(&[], |feed| &feed.notices)
    }

    // Why: the rows a mark of `scope` is drawn on.
    #[must_use]
    pub fn in_scope(&self, scope: &MarkScope) -> Vec<RowRef> {
        match scope {
            MarkScope::One(row) => vec![row.clone()],
            MarkScope::All => self
                .marks
                .iter()
                .filter(|(_, mark)| *mark == NoticeMark::Marking)
                .map(|(row, _)| row.clone())
                .collect(),
        }
    }

    // Why: the instance's count, less the notices whose mark is in flight,
    // which the inbox already draws read.
    #[must_use]
    pub fn unread(&self) -> u64 {
        let Some(feed) = &self.feed else {
            return 0;
        };
        let marking = feed
            .notices
            .iter()
            .filter(|n| n.unread && self.mark(&n.id) == NoticeMark::Marking)
            .count();
        feed.unread
            .saturating_sub(u64::try_from(marking).unwrap_or(u64::MAX))
    }

    #[must_use]
    pub fn load(&self) -> FeedLoad {
        let l = self.locale;
        let failed = |problem: &NoticesProblem| match problem {
            NoticesProblem::Withheld { .. } => FeedLoad::Refused {
                reason: problem.text(l),
            },
            other => FeedLoad::Failed {
                cause: other.text(l),
            },
        };
        let Some(feed) = &self.feed else {
            return self.read_failed.as_ref().map_or(FeedLoad::Loading, failed);
        };
        let empty = feed.notices.is_empty();
        match &feed.standing {
            FeedStanding::Connecting => FeedLoad::Loading,
            FeedStanding::Closed(problem) => failed(problem),
            FeedStanding::Live if empty => FeedLoad::Empty,
            FeedStanding::Live => FeedLoad::Ready,
            FeedStanding::Failing { problem, .. } if empty => failed(problem),
            FeedStanding::Failing { problem, since } => FeedLoad::Stale {
                since: since.unwrap_or(Elapsed::Now),
                cause: problem.text(l),
            },
        }
    }

    // Why: where opening the shown notice stands. A notice about nothing
    // leads nowhere, so its detail is the row alone once its mark settled.
    #[must_use]
    pub fn opening(&self) -> Option<NotificationOpening> {
        let opened = self.opening.as_ref()?;
        if self.notice(&opened.row).is_none() {
            return Some(NotificationOpening::Unknown);
        }
        let cause = || {
            self.failed
                .as_ref()
                .map(|problem| problem.text(self.locale))
                .unwrap_or_default()
        };
        match (self.mark(&opened.row), opened.stay) {
            (NoticeMark::Settled, Stay::Plain) => None,
            (NoticeMark::Marking, _) => Some(NotificationOpening::Resolving),
            (NoticeMark::Refused, _) => Some(NotificationOpening::Failed { cause: cause() }),
            (NoticeMark::Settled, Stay::Elsewhere) => Some(NotificationOpening::Unavailable {
                destination: NoticesSay::Elsewhere.text(self.locale).to_owned(),
            }),
        }
    }

    #[must_use]
    pub fn hides_read(&self) -> bool {
        self.hide_read.unwrap_or_else(|| {
            let notices = self.notices();
            !notices.is_empty() && self.unread() == 0
        })
    }

    #[must_use]
    pub fn group_of(&self, key: &str) -> Option<group::NoticeGroup> {
        group::group(self.notices())
            .into_iter()
            .find_map(|entry| match entry {
                group::InboxEntry::Group(g) if g.key == key => Some(g),
                _ => None,
            })
    }

    // Why: the inbox as its page draws it.
    #[must_use]
    pub fn inbox(&self) -> InboxModel {
        let l = self.locale;
        let feed = self.feed.as_ref();
        InboxModel {
            load: self.load(),
            notices: self.notices().to_vec(),
            unread: self.unread(),
            capped: feed.is_some_and(|f| f.capped),
            more: feed.is_some_and(|f| f.more),
            marks: self.marks.clone(),
            action_failed: self.failed.as_ref().map(|problem| problem.text(l)),
            push: self.push.as_ref().map(|push| push.banner(l)),
            opening: self.opening(),
            locale: l,
            filter: self.filter,
            picked: self.picked.clone(),
            expanded: self.expanded.clone(),
            hide_read: self.hides_read(),
        }
    }
}
