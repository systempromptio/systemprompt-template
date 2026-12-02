//! The sync as one calm line under the tree: while it runs, its figures
//! (items, bytes) as plain tabular text and a bar that fills only once the
//! total is known; at rest, a quiet line. A conflict or a failure gets a row of
//! its own with the cause and the way forward. At Compact those rows fold
//! into one summary line that opens them, so a phone keeps its tree in view.
//! Changes are announced politely, so a reader hears a sync start and land
//! without losing place.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps, ButtonSize};
use systemprompt_ui_components::chip::ChipTone;
use systemprompt_ui_components::indicators::ProgressBar;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, LiveRegion, col, el, icon, row, text};
use systemprompt_ui_components::typography::TextRole;

use super::marks::chip;
use super::model::{SyncIssue, SyncProgress};
use super::row::{height, target};
use super::{Dispatch, DriveIntent, strings};
use crate::look;
use crate::transcript::explain;

pub const SYNC_KEY: &str = "drive-sync";
pub(crate) const ISSUES_TOGGLE_KEY: &str = "sync-issues-toggle";

// Why: the pair's shared width, in tall rows: room for the longer label,
// Sync again, so Resolve above it is the same box.
const ACTION_ROWS: f32 = 2.5;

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
pub(super) struct Tray {
    pub paused: bool,
    pub open: bool,
}

#[expect(
    clippy::too_many_lines,
    reason = "one element tree or match, read top to bottom"
)]
pub(super) fn sync_line<S: 'static>(
    t: &Tokens,
    sync: &SyncProgress,
    tray: Tray,
    size: SizeClass,
    send: Dispatch<S>,
) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    let items = strings::items(sync.items, sync.items_total);
    let moved = strings::moved(sync.bytes, sync.bytes_total);
    // Why: offline, the sync is waiting rather than done, whatever it last
    // reported.
    let running = sync.running && !tray.paused;
    let rest = if tray.paused {
        strings::SYNC_PAUSED
    } else {
        strings::SYNCED
    };
    let words = if running {
        strings::syncing(&items, &moved)
    } else {
        rest.to_owned()
    };
    let meta = look::tabular(TextRole::Meta.style(t, size));
    let figure = |key: &str, words: String| {
        text(words)
            .key(key.to_owned())
            .font(meta)
            .color(k.c.text_muted)
            .a11y_hidden()
    };
    let mut line = row()
        .key("sync-figures")
        .w_full()
        .min_h(height(t, size))
        .gap(s.xs)
        .center_y();
    line = if running {
        let line = line
            .child(
                text(strings::SYNCING)
                    .font(TextRole::BodyStrong.style(t, size))
                    .color(k.c.text_base)
                    .a11y_hidden(),
            )
            .child(figure("sync-items", items));
        // Why: a phone's one line keeps the count; the bytes are in the
        // label and the bar.
        if size.is_compact() {
            line
        } else {
            line.child(figure("sync-bytes", moved))
        }
    } else {
        line.child(
            text(rest)
                .key("sync-rest")
                .font(TextRole::Meta.style(t, size))
                .color(k.c.text_muted)
                .shrink()
                .min_w(s.none)
                .truncate()
                .a11y_hidden(),
        )
    };
    let problems = !sync.conflicts.is_empty() || !sync.failures.is_empty();
    let folds = size.is_compact() && problems;
    if folds {
        line = line
            .child(el().grow(1.0))
            .child(summary(t, sync, tray.open, size, send));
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
                .label(strings::SYNC)
                .w_full(),
        );
    }
    if folds && !tray.open {
        return root;
    }
    if !sync.conflicts.is_empty() {
        let heading = strings::conflicts(sync.conflicts.len());
        root = root.child(issues(
            t,
            ("sync-conflicts", &heading, &sync.conflicts),
            true,
            size,
            send,
        ));
    }
    if !sync.failures.is_empty() {
        let heading = strings::failures(sync.failures.len());
        root = root.child(issues(
            t,
            ("sync-failures", &heading, &sync.failures),
            false,
            size,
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
    size: SizeClass,
    send: Dispatch<S>,
) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    let (conflicts, failures) = (sync.conflicts.len(), sync.failures.len());
    let mut pill = row()
        .key(ISSUES_TOGGLE_KEY)
        .role("button")
        .label(strings::issues_summary(conflicts, failures, open))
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
        chip(t, &strings::problems(conflicts + failures), tone, size).key("sync-problem-count"),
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
        .on_press(move |state: &mut S| send(state, DriveIntent::ToggleSyncIssues))
}

fn issues<S: 'static>(
    t: &Tokens,
    (key, heading, list): (&str, &str, &[SyncIssue]),
    conflict: bool,
    size: SizeClass,
    send: Dispatch<S>,
) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    let (word, tone, next) = if conflict {
        (strings::CONFLICT, ChipTone::Warning, strings::NEXT_CONFLICT)
    } else {
        (strings::NOT_SYNCED, ChipTone::Danger, strings::NEXT_SYNC)
    };
    // Why: the group's heading is its label; on screen each row carries the
    // tone's word beside its name, as the tree's row does.
    let mut group = col()
        .key(key.to_owned())
        .role("group")
        .label(heading.to_owned())
        .w_full()
        .gap(s.xxs);
    for issue in list {
        let id = issue.id.clone();
        let (label, intent): (&str, DriveIntent) = if conflict {
            (strings::RESOLVE, DriveIntent::Resolve(id))
        } else {
            (strings::RETRY_SYNC, DriveIntent::RetrySync)
        };
        // Why: Resolve and Sync again are one pair: the same kind, size and
        // height, so the two rows' actions read as one column.
        let action = ButtonProps::new(format!("{key}-{}-act", issue.id.as_str()), label)
            .kind(ButtonKind::Secondary)
            .size(ButtonSize::Small)
            .view(t, move |state: &mut S| send(state, intent.clone()))
            .min_h(look::control_height(t, size).max(target(t, size)))
            .min_w(t.layout.row_tall * ACTION_ROWS);
        group = group.child(
            row()
                .key(format!("{key}-{}", issue.id.as_str()))
                .w_full()
                .gap(s.sm)
                .center_y()
                .flex_wrap()
                .child(
                    // Why: in the narrow working pane the action wraps under
                    // the name rather than squeezing it to nothing.
                    col()
                        .grow(1.0)
                        .shrink()
                        .min_w(t.layout.row_tall * ACTION_ROWS)
                        .child(
                            row()
                                .gap(s.xs)
                                .center_y()
                                .min_w(s.none)
                                .child(
                                    text(issue.name.clone())
                                        .font(TextRole::Body.style(t, size))
                                        .color(k.c.text_base)
                                        .shrink()
                                        .min_w(s.none)
                                        .truncate_middle(),
                                )
                                .child(chip(t, word, tone, size)),
                        )
                        .child(
                            text(explain(&issue.cause, next))
                                .font(TextRole::Meta.style(t, size))
                                .color(k.c.text_muted)
                                .wrap(),
                        ),
                )
                .child(action),
        );
    }
    group
}
