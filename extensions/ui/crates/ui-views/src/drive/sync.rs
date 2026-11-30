//! The sync as one calm line under the tree: while it runs, its figures
//! (items, bytes) roll in tabular digits and a bar fills only once the total
//! is known; at rest, a quiet line. A conflict or a failure gets a row of
//! its own with the cause and the way forward. Changes are announced
//! politely, so a reader hears a sync start and land without losing place.

use systemprompt_ui_components::badge::Badge;
use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::feedback::Tone;
use systemprompt_ui_components::indicators::ProgressBar;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, LiveRegion, col, icon, row, text};
use systemprompt_ui_components::theme::rune_kit::{RollingText, glyphs};

use super::model::{SyncIssue, SyncProgress};
use super::row::{height, target};
use super::{Dispatch, DriveIntent, strings};
use crate::look;
use crate::transcript::explain;

pub const SYNC_KEY: &str = "drive-sync";

// Why: a fraction only from a known, non-zero total; an unknown total is
// not a bar at zero, it is no bar.
fn fraction(done: u64, total: Option<u64>) -> Option<f32> {
    let total = total.filter(|n| *n > 0)?;
    let ratio = done.min(total) as f64 / total as f64;
    Some(ratio as f32)
}

pub(super) fn sync_line<S: 'static>(
    t: &Tokens,
    sync: &SyncProgress,
    paused: bool,
    size: SizeClass,
    send: Dispatch<S>,
) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    let items = strings::items(sync.items, sync.items_total);
    let moved = strings::moved(sync.bytes, sync.bytes_total);
    // Why: offline, the sync is waiting rather than done, whatever it last
    // reported.
    let running = sync.running && !paused;
    let rest = if paused {
        strings::SYNC_PAUSED
    } else {
        strings::SYNCED
    };
    let words = if running {
        strings::syncing(&items, &moved)
    } else {
        rest.to_owned()
    };
    let roll = |key: &str, words: String| {
        RollingText::new(key, words)
            .font(look::tabular(k.ty.small))
            .color(k.c.text_muted)
            .spring(t.motion.control)
            .build(k)
            .a11y_hidden()
    };
    let mut line = row()
        .key("sync-figures")
        .w_full()
        .min_h(height(t, size))
        .gap(s.xs)
        .center_y()
        .child(
            icon(&glyphs::FOLDER, t.icons.sm)
                .color(k.c.icon_muted)
                .a11y_hidden(),
        );
    line = if running {
        line.child(
            text(strings::SYNCING)
                .font(k.ty.small_medium)
                .color(k.c.text_base)
                .a11y_hidden(),
        )
        .child(roll("sync-items", items))
        .child(roll("sync-bytes", moved))
    } else {
        line.child(
            text(rest)
                .key("sync-rest")
                .font(k.ty.small)
                .color(k.c.text_muted)
                .a11y_hidden(),
        )
    };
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
    if !sync.conflicts.is_empty() {
        let heading = strings::conflicts(sync.conflicts.len());
        root = root.child(issues(
            t,
            ("sync-conflicts", &heading, &sync.conflicts),
            Tone::Warning,
            size,
            send,
        ));
    }
    if !sync.failures.is_empty() {
        let heading = strings::failures(sync.failures.len());
        root = root.child(issues(
            t,
            ("sync-failures", &heading, &sync.failures),
            Tone::Danger,
            size,
            send,
        ));
    }
    root
}

fn issues<S: 'static>(
    t: &Tokens,
    (key, heading, list): (&str, &str, &[SyncIssue]),
    tone: Tone,
    size: SizeClass,
    send: Dispatch<S>,
) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    let conflict = tone == Tone::Warning;
    let badge = if conflict {
        strings::CONFLICT
    } else {
        strings::NOT_SYNCED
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
        let next = if conflict {
            strings::NEXT_CONFLICT
        } else {
            strings::NEXT_SYNC
        };
        let id = issue.id.clone();
        let (label, intent): (String, DriveIntent) = if conflict {
            (strings::RESOLVE.to_owned(), DriveIntent::Resolve(id))
        } else {
            (strings::RETRY_SYNC.to_owned(), DriveIntent::RetrySync)
        };
        let action = ButtonProps::new(format!("{key}-{}-act", issue.id.as_str()), label)
            .kind(ButtonKind::Secondary)
            .view(t, move |state: &mut S| send(state, intent.clone()))
            .min_h(look::control_height(t, size).max(target(t, size)));
        group = group.child(
            row()
                .key(format!("{key}-{}", issue.id.as_str()))
                .w_full()
                .gap(s.sm)
                .center_y()
                .child(
                    col()
                        .grow(1.0)
                        .shrink()
                        .min_w(s.none)
                        .child(
                            row()
                                .gap(s.xs)
                                .center_y()
                                .min_w(s.none)
                                .child(
                                    text(issue.name.clone())
                                        .font(k.ty.ui)
                                        .color(k.c.text_base)
                                        .shrink()
                                        .min_w(s.none)
                                        .truncate_middle(),
                                )
                                .child(Badge::new(badge).tone(tone).build(t).a11y_hidden()),
                        )
                        .child(
                            text(explain(&issue.cause, next))
                                .font(k.ty.small)
                                .color(k.c.text_muted)
                                .wrap(),
                        ),
                )
                .child(action),
        );
    }
    group
}
