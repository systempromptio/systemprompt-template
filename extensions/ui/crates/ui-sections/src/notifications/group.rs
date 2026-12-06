//! The inbox as rows of provenance.
//!
//! Who acted, what kind of event, which part of the app it came from, and
//! the groups a burst of one actor's notices of one kind on one day folds
//! into. Pure: no clock, no host.

use super::model::{Notice, NoticeDay};
use crate::row::RowRef;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PartialOrd, Ord)]
pub enum NoticeSource {
    Drive,
    Messages,
    Scheduled,
    Crm,
    Brain,
    #[default]
    System,
}

impl NoticeSource {
    pub const ALL: [Self; 6] = [
        Self::Drive,
        Self::Messages,
        Self::Scheduled,
        Self::Crm,
        Self::Brain,
        Self::System,
    ];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum NoticeKind {
    Shared,
    Mentioned,
    Published,
    IssueReported,
    IssueChanged,
    #[default]
    Other,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct Actor {
    pub key: String,
    pub name: String,
    pub agent: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Provenance {
    pub kind: NoticeKind,
    pub actor: Option<Actor>,
    pub source: NoticeSource,
    // Why: the thing the notice is about (a file name), drawn alone inside a
    // group in place of the repeated sentence.
    pub item: String,
    pub coalesce: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum InboxFilter {
    #[default]
    All,
    Unread,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NoticeGroup {
    pub key: String,
    pub actor: Actor,
    pub kind: NoticeKind,
    pub source: NoticeSource,
    pub day: NoticeDay,
    pub notices: Vec<Notice>,
}

impl NoticeGroup {
    #[must_use]
    pub fn count(&self) -> u64 {
        self.notices
            .iter()
            .map(|n| u64::from(n.from.coalesce.max(1)))
            .sum()
    }

    #[must_use]
    pub fn unread(&self) -> usize {
        self.notices.iter().filter(|n| n.unread).count()
    }

    #[must_use]
    pub fn unread_ids(&self) -> Vec<RowRef> {
        self.notices
            .iter()
            .filter(|n| n.unread)
            .map(|n| n.id.clone())
            .collect()
    }

    #[must_use]
    pub fn newest(&self) -> Option<&Notice> {
        self.notices.first()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InboxEntry {
    One(Notice),
    Group(NoticeGroup),
}

impl InboxEntry {
    #[must_use]
    pub const fn day(&self) -> NoticeDay {
        match self {
            Self::One(n) => n.day,
            Self::Group(g) => g.day,
        }
    }
}

const fn day_key(day: NoticeDay) -> &'static str {
    match day {
        NoticeDay::Today => "today",
        NoticeDay::Yesterday => "yesterday",
        NoticeDay::PreviousWeek => "week",
        NoticeDay::PreviousMonth => "month",
        NoticeDay::Older => "older",
    }
}

const fn kind_key(kind: NoticeKind) -> &'static str {
    match kind {
        NoticeKind::Shared => "shared",
        NoticeKind::Mentioned => "mentioned",
        NoticeKind::Published => "published",
        NoticeKind::IssueReported => "issue-reported",
        NoticeKind::IssueChanged => "issue-changed",
        NoticeKind::Other => "other",
    }
}

#[must_use]
pub fn group_key(notice: &Notice) -> Option<String> {
    let actor = notice.from.actor.as_ref()?;
    Some(format!(
        "{}~{}~{}",
        actor.key,
        kind_key(notice.from.kind),
        day_key(notice.day)
    ))
}

// Why: notices arrive newest first; a group stands where its newest notice
// would, and a key met only once stays a plain row.
#[must_use]
pub fn group(notices: &[Notice]) -> Vec<InboxEntry> {
    let keys: Vec<Option<String>> = notices.iter().map(group_key).collect();
    let mut out: Vec<InboxEntry> = Vec::new();
    for (notice, key) in notices.iter().zip(&keys) {
        let shared = key
            .as_ref()
            .filter(|k| keys.iter().filter(|o| o.as_ref() == Some(*k)).count() > 1);
        let (Some(key), Some(actor)) = (shared, notice.from.actor.as_ref()) else {
            out.push(InboxEntry::One(notice.clone()));
            continue;
        };
        let existing = out.iter_mut().find_map(|entry| match entry {
            InboxEntry::Group(g) if &g.key == key => Some(g),
            _ => None,
        });
        match existing {
            Some(g) => g.notices.push(notice.clone()),
            None => out.push(InboxEntry::Group(NoticeGroup {
                key: key.clone(),
                actor: actor.clone(),
                kind: notice.from.kind,
                source: notice.from.source,
                day: notice.day,
                notices: vec![notice.clone()],
            })),
        }
    }
    out
}

#[must_use]
pub fn sources_present(notices: &[Notice]) -> Vec<NoticeSource> {
    NoticeSource::ALL
        .into_iter()
        .filter(|s| notices.iter().any(|n| n.from.source == *s))
        .collect()
}

// Why: what the filter, the picked sources (none picked is every source)
// and Hide read leave on the page.
#[must_use]
pub fn visible(
    notices: &[Notice],
    filter: InboxFilter,
    sources: &[NoticeSource],
    hide_read: bool,
) -> Vec<Notice> {
    notices
        .iter()
        .filter(|n| filter == InboxFilter::All || n.unread)
        .filter(|n| !hide_read || n.unread)
        .filter(|n| sources.is_empty() || sources.contains(&n.from.source))
        .cloned()
        .collect()
}

// Why: one toast speaks for a burst; it names the actor and kind when every
// arrival shares them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArrivalSummary {
    pub count: u64,
    pub actor: Option<Actor>,
    pub kind: Option<NoticeKind>,
    pub source: Option<NoticeSource>,
}

const MANY_ARRIVALS: usize = 3;

#[must_use]
pub fn summarise_arrivals(arrivals: &[Notice]) -> Option<ArrivalSummary> {
    let alike = |a: &Notice, b: &Notice| {
        a.from.actor.is_some()
            && a.from.actor.as_ref().map(|x| &x.key) == b.from.actor.as_ref().map(|x| &x.key)
            && a.from.kind == b.from.kind
    };
    let repeated = arrivals
        .iter()
        .enumerate()
        .any(|(i, a)| arrivals.iter().skip(i + 1).any(|b| alike(a, b)));
    if arrivals.len() <= MANY_ARRIVALS && !repeated {
        return None;
    }
    let first = arrivals.first()?;
    let one_kind = arrivals.iter().all(|n| alike(first, n));
    let count = arrivals
        .iter()
        .map(|n| u64::from(n.from.coalesce.max(1)))
        .sum();
    let source = arrivals
        .iter()
        .all(|n| n.from.source == first.from.source)
        .then_some(first.from.source);
    Some(ArrivalSummary {
        count,
        actor: one_kind.then(|| first.from.actor.clone()).flatten(),
        kind: one_kind.then_some(first.from.kind),
        source,
    })
}

#[cfg(test)]
#[path = "group_tests.rs"]
mod tests;
