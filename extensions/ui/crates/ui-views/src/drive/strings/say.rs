//! The Drive's sentences built from its catalogue: counts, sizes, times
//! and the lines that carry a name or a path.

use systemprompt_ui_components::locale::{Catalogue, Locale, Plural};
use systemprompt_ui_screens::destinations::{DestinationAdmission, NotAdmittedReason};

use super::DrivePageWords as W;
use crate::drive::model::{DriveEntry, DriveSort, EntryKind, EntrySync};
use crate::transcript::explain;

// Why: the folded crumb is drawn as an ellipsis, which no language words.
pub(crate) const FOLDED: &str = "\u{2026}";

const MS_PER_MINUTE: i64 = 60_000;
const MINUTES_PER_HOUR: i64 = 60;
const MINUTES_PER_DAY: i64 = 1440;
const BYTES_PER_UNIT: f64 = 1024.0;

// Why: an unadmitted Drive says why in one line, not a page.
#[must_use]
pub(crate) fn not_admitted(
    locale: Locale,
    admission: DestinationAdmission,
) -> Option<&'static str> {
    let key = match admission {
        DestinationAdmission::Admitted | DestinationAdmission::Unstated => return None,
        DestinationAdmission::NotAdmitted(NotAdmittedReason::HostWithheld) => W::HarnessWithheld,
        DestinationAdmission::NotAdmitted(NotAdmittedReason::ExtensionNotAdmitted) => {
            W::ExtensionNotAdmitted
        },
    };
    Some(key.text(locale))
}

#[must_use]
pub(crate) fn review_from(locale: Locale, author: &str) -> String {
    W::ReviewFrom.say(locale, &[("author", author)])
}

#[must_use]
pub(crate) fn accept_from(locale: Locale, author: &str) -> String {
    W::AcceptFrom.say(locale, &[("author", author)])
}

#[must_use]
pub(crate) fn reject_from(locale: Locale, author: &str) -> String {
    W::RejectFrom.say(locale, &[("author", author)])
}

#[must_use]
pub(crate) fn syncs_to(locale: Locale, path: &str) -> String {
    W::SyncsTo.say(locale, &[("path", path)])
}

#[must_use]
pub(crate) fn comment_label(locale: Locale, author: &str, body: &str, ago: &str) -> String {
    W::CommentLabel.say(locale, &[("author", author), ("body", body), ("ago", ago)])
}

#[must_use]
pub(crate) fn sort_label(locale: Locale, sort: DriveSort) -> String {
    let order = match sort {
        DriveSort::Updated => W::SortUpdated,
        DriveSort::Name => W::SortName,
        DriveSort::Size => W::SortSize,
    };
    W::SortBy.say(locale, &[("order", order.text(locale))])
}

const fn kind(kind: EntryKind) -> W {
    match kind {
        EntryKind::Folder => W::KindFolder,
        EntryKind::Markdown => W::KindMarkdown,
        EntryKind::Text => W::KindText,
        EntryKind::Code => W::KindCode,
        EntryKind::Image => W::KindImage,
        EntryKind::Other => W::KindOther,
    }
}

#[must_use]
pub(crate) fn sync(locale: Locale, sync: &EntrySync) -> &'static str {
    let key = match sync {
        EntrySync::Synced => W::SyncIn,
        EntrySync::Syncing => W::Syncing,
        EntrySync::Pending => W::SyncPending,
        EntrySync::Conflict => W::SyncTwoPlaces,
        EntrySync::Failed { .. } => W::NotSynced,
        EntrySync::CloudOnly => W::SyncCloudOnly,
    };
    key.text(locale)
}

// Why: a row's description: its kind, when it changed, how it stands
// against the sync, its access, and a failure's way forward.
#[must_use]
pub(crate) fn describe(locale: Locale, entry: &DriveEntry) -> String {
    let mut parts = vec![
        kind(entry.kind).text(locale).to_owned(),
        W::Modified.say(locale, &[("when", &entry.modified.absolute)]),
        sync(locale, &entry.sync).to_owned(),
    ];
    if let Some(access) = &entry.access {
        parts.push(access.clone());
    }
    if let EntrySync::Failed { cause } = &entry.sync {
        parts.push(explain(cause, W::NextSync.text(locale)));
    }
    parts.join(", ")
}

#[must_use]
pub(crate) fn denied(locale: Locale, rule: Option<&str>) -> String {
    rule.map_or_else(
        || W::DeniedPolicy.text(locale).to_owned(),
        |rule| W::DeniedRule.say(locale, &[("rule", rule)]),
    )
}

#[must_use]
pub(crate) fn saved(locale: Locale, when: &str) -> String {
    W::Saved.say(locale, &[("when", when)])
}

#[must_use]
pub(crate) fn folded(locale: Locale, names: &[&str]) -> String {
    W::Folded.say(locale, &[("names", &names.join(", "))])
}

fn counted(locale: Locale, (one, other): (W, W), n: u64) -> String {
    Plural::new(one, other).say(locale, n, &[])
}

fn wide(n: usize) -> u64 {
    u64::try_from(n).unwrap_or(u64::MAX)
}

// Why: the collapsed tray's one line: how many documents need a look, and
// whether pressing it shows or hides them.
#[must_use]
pub(crate) fn issues_summary(
    locale: Locale,
    conflicts: usize,
    failures: usize,
    open: bool,
) -> String {
    let mut parts = Vec::new();
    if conflicts > 0 {
        parts.push(self::conflicts(locale, conflicts));
    }
    if failures > 0 {
        parts.push(self::failures(locale, failures));
    }
    let verb = if open { W::HideIssues } else { W::ShowIssues };
    W::IssuesSummary.say(
        locale,
        &[("parts", &parts.join(", ")), ("verb", verb.text(locale))],
    )
}

#[must_use]
pub(crate) fn problems(locale: Locale, n: usize) -> String {
    counted(locale, (W::ProblemOne, W::ProblemOther), wide(n))
}

#[must_use]
pub(crate) fn conflicts(locale: Locale, n: usize) -> String {
    counted(locale, (W::ConflictOne, W::ConflictOther), wide(n))
}

#[must_use]
pub(crate) fn failures(locale: Locale, n: usize) -> String {
    counted(locale, (W::FailureOne, W::FailureOther), wide(n))
}

// Why: the mark between thousands; French groups with a narrow space.
const fn thousands_mark(locale: Locale) -> &'static str {
    match locale {
        Locale::En => ",",
        Locale::Es | Locale::Nl => ".",
        Locale::Fr => "\u{202f}",
    }
}

// Why: a figure grouped by thousands in the language's own mark.
fn grouped(locale: Locale, n: u64) -> String {
    let digits = n.to_string();
    let mark = thousands_mark(locale);
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push_str(mark);
        }
        out.push(c);
    }
    out
}

fn count(locale: Locale, n: u64) -> String {
    let key = Plural::new(W::ItemOne, W::ItemOther).key(locale, n);
    key.say(locale, &[("count", &grouped(locale, n))])
}

#[must_use]
fn bytes(locale: Locale, n: u64) -> String {
    const UNITS: [W; 4] = [W::Kilobytes, W::Megabytes, W::Gigabytes, W::Terabytes];
    if n < 1024 {
        return W::Bytes.say(locale, &[("size", &n.to_string())]);
    }
    let mut value = n as f64 / BYTES_PER_UNIT;
    let mut unit = 0;
    while value >= BYTES_PER_UNIT && unit < UNITS.len() - 1 {
        value /= BYTES_PER_UNIT;
        unit += 1;
    }
    let size = format!("{value:.1}").replace('.', W::DecimalMark.text(locale));
    UNITS[unit].say(locale, &[("size", &size)])
}

// Why: the calm line under the tree while a sync runs; the totals join only
// once the sync has listed what it moves.
#[must_use]
pub(crate) fn items(locale: Locale, done: u64, total: Option<u64>) -> String {
    total.map_or_else(
        || count(locale, done),
        |total| {
            W::OfTotal.say(
                locale,
                &[
                    ("done", &grouped(locale, done)),
                    ("total", &count(locale, total)),
                ],
            )
        },
    )
}

#[must_use]
pub(crate) fn moved(locale: Locale, done: u64, total: Option<u64>) -> String {
    total.map_or_else(
        || bytes(locale, done),
        |total| {
            W::OfTotal.say(
                locale,
                &[
                    ("done", &bytes(locale, done)),
                    ("total", &bytes(locale, total)),
                ],
            )
        },
    )
}

#[must_use]
pub(crate) fn syncing(locale: Locale, items: &str, moved: &str) -> String {
    W::SyncingFigures.say(locale, &[("items", items), ("moved", moved)])
}

#[must_use]
pub(crate) fn revision(locale: Locale, label: &str, by: &str, when: &str) -> String {
    W::Revision.say(locale, &[("label", label), ("by", by), ("when", when)])
}

// Why: lists say times relative; the row's label carries the absolute one.
#[must_use]
pub(crate) fn ago(locale: Locale, ms: i64) -> String {
    let minutes = ms / MS_PER_MINUTE;
    let (key, n) = match minutes {
        i64::MIN..=0 => return W::AgoNow.text(locale).to_owned(),
        1..MINUTES_PER_HOUR => (W::AgoMinutes, minutes),
        MINUTES_PER_HOUR..MINUTES_PER_DAY => (W::AgoHours, minutes / MINUTES_PER_HOUR),
        _ => (W::AgoDays, minutes / MINUTES_PER_DAY),
    };
    key.say(locale, &[("count", &n.to_string())])
}
