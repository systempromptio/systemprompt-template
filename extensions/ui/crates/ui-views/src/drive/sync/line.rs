//! The sync as one calm line under the tree: while it runs, its figures
//! (items, bytes) as plain tabular text and a bar that fills only once the
//! total is known; at rest, a quiet line. A conflict or a failure gets a row of
//! its own with the cause and the way forward. At Compact those rows fold
//! into one summary line that opens them, so a phone keeps its tree in view.
//! Changes are announced politely, so a reader hears a sync start and land
//! without losing place.

use systemprompt_ui_components::chip::ChipTone;
use systemprompt_ui_components::indicators::ProgressBar;
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, LiveRegion, col, el, icon, row, text};
use systemprompt_ui_components::typography::TextRole;

use super::SyncAct;
use super::issues::issues;
use crate::drive::marks::chip;
use crate::drive::model::SyncProgress;
use crate::drive::row::{height, target};
use crate::drive::strings;
use crate::drive::strings::DrivePageWords as W;
use crate::look;

pub const SYNC_KEY: &str = "drive-sync";
const ISSUES_TOGGLE_KEY: &str = "sync-issues-toggle";

// Why: a fraction only from a known, non-zero total; an unknown total is
// not a bar at zero, it is no bar.
fn fraction(done: u64, total: Option<u64>) -> Option<f32> {
    let total = total.filter(|n| *n > 0)?;
    let ratio = done.min(total) as f64 / total as f64;
    Some(ratio as f32)
}

// Why: what the tray is drawn from besides the figures: whether the
// connection is down and whether its problem rows are open.
#[derive(Clone, Copy)]
pub(in crate::drive) struct Tray {
    pub paused: bool,
    pub open: bool,
    pub locale: Locale,
}

// Why: the line itself: the word and its figures while the sync runs, the
// resting word otherwise.
fn figures(
    t: &Tokens,
    (running, rest): (bool, &'static str),
    (items, moved): (String, String),
    (size, locale): (SizeClass, Locale),
) -> El {
    let k = &t.kit;
    let meta = look::tabular(TextRole::Meta.style(t, size));
    let figure = |key: &str, words: String| {
        text(words)
            .key(key.to_owned())
            .font(meta)
            .color(k.c.text_muted)
            .a11y_hidden()
    };
    let line = row()
        .key("sync-figures")
        .w_full()
        .min_h(height(t, size))
        .gap(t.layout.space.xs)
        .center_y();
    if !running {
        return line.child(
            text(rest)
                .key("sync-rest")
                .font(TextRole::Meta.style(t, size))
                .color(k.c.text_muted)
                .shrink()
                .min_w(t.layout.space.none)
                .truncate()
                .a11y_hidden(),
        );
    }
    let line = line
        .child(
            text(W::Syncing.text(locale))
                .font(TextRole::BodyStrong.style(t, size))
                .color(k.c.text_base)
                .a11y_hidden(),
        )
        .child(figure("sync-items", items));
    // Why: a phone's one line keeps the count; the bytes are in the label
    // and the bar.
    if size.is_compact() {
        line
    } else {
        line.child(figure("sync-bytes", moved))
    }
}

pub(in crate::drive) fn sync_line<S: 'static>(
    t: &Tokens,
    sync: &SyncProgress,
    tray: Tray,
    size: SizeClass,
    send: impl Fn(&mut S, SyncAct) + Copy + 'static,
) -> El {
    let s = &t.layout.space;
    let locale = tray.locale;
    let items = strings::items(locale, sync.items, sync.items_total);
    let moved = strings::moved(locale, sync.bytes, sync.bytes_total);
    // Why: offline, the sync is waiting rather than done, whatever it last
    // reported.
    let running = sync.running && !tray.paused;
    let rest = if tray.paused {
        W::SyncPaused.text(locale)
    } else {
        W::Synced.text(locale)
    };
    let words = if running {
        strings::syncing(locale, &items, &moved)
    } else {
        rest.to_owned()
    };
    let mut line = figures(t, (running, rest), (items, moved), (size, locale));
    let problems = !sync.conflicts.is_empty() || !sync.failures.is_empty();
    let folds = size.is_compact() && problems;
    if folds {
        line = line
            .child(el().grow(1.0))
            .child(summary(t, sync, tray.open, (size, locale), send));
    }
    let mut root = col()
        .key(SYNC_KEY)
        .role("status")
        .label(words)
        .live_region(LiveRegion::Polite)
        .w_full()
        .gap(s.xxs)
        .child(line);
    if let Some(f) = fraction(sync.items, sync.items_total).filter(|_| running) {
        root = root.child(
            ProgressBar::new("sync-bar")
                .fraction(f)
                .build(t)
                .label(W::Sync.text(locale))
                .w_full(),
        );
    }
    if folds && !tray.open {
        return root;
    }
    if !sync.conflicts.is_empty() {
        let heading = strings::conflicts(locale, sync.conflicts.len());
        root = root.child(issues(
            t,
            ("sync-conflicts", &heading, &sync.conflicts),
            true,
            (size, locale),
            send,
        ));
    }
    if !sync.failures.is_empty() {
        let heading = strings::failures(locale, sync.failures.len());
        root = root.child(issues(
            t,
            ("sync-failures", &heading, &sync.failures),
            false,
            (size, locale),
            send,
        ));
    }
    root
}

// Why: the folded tray at Compact: a chip per kind of problem with its
// count, and a chevron that turns as the rows open; one target.
fn summary<S: 'static>(
    t: &Tokens,
    sync: &SyncProgress,
    open: bool,
    (size, locale): (SizeClass, Locale),
    send: impl Fn(&mut S, SyncAct) + Copy + 'static,
) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    let (conflicts, failures) = (sync.conflicts.len(), sync.failures.len());
    let mut pill = row()
        .key(ISSUES_TOGGLE_KEY)
        .role("button")
        .label(strings::issues_summary(locale, conflicts, failures, open))
        .expanded(open)
        .min_h(target(t, size))
        .px(s.xs)
        .gap(s.xxs)
        .center_y()
        .radius(k.radius.sm);
    // Why: one chip for every problem, in the gravest tone among them, so
    // the line fits a phone; the rows it opens say which is which.
    let tone = if failures > 0 {
        ChipTone::Danger
    } else {
        ChipTone::Warning
    };
    pill = pill.child(
        chip(
            t,
            &strings::problems(locale, conflicts + failures),
            tone,
            size,
        )
        .key("sync-problem-count"),
    );
    let turn = if open { std::f32::consts::PI } else { 0.0 };
    pill = pill.child(
        icon(k.glyph.chevron_down, t.icons.md)
            .color(k.c.icon_muted)
            .rotate(turn)
            .rotate_motion(t.motion.disclosure)
            .a11y_hidden(),
    );
    let pill = systemprompt_ui_components::focus::ring(t, pill.focusable(true));
    k.interactive(pill)
        .on_press(move |state: &mut S| send(state, SyncAct::ToggleIssues))
}
