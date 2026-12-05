//! The sync's problem rows: each document it could not settle with its
//! name, the tone's word, the cause and the way forward, and the one action
//! that settles it.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps, ButtonSize};
use systemprompt_ui_components::chip::ChipTone;
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, row, text};
use systemprompt_ui_components::typography::TextRole;

use super::SyncAct;
use crate::drive::marks::chip;
use crate::drive::model::SyncIssue;
use crate::drive::row::target;
use crate::drive::strings::DriveWords as W;
use crate::look;
use crate::transcript::explain;

// Why: the pair's shared width, in tall rows: room for the longer label,
// Sync again, so Resolve above it is the same box.
const ACTION_ROWS: f32 = 2.5;

#[expect(
    clippy::too_many_lines,
    reason = "one element tree or match, read top to bottom"
)]
pub(super) fn issues<S: 'static>(
    t: &Tokens,
    (key, heading, list): (&str, &str, &[SyncIssue]),
    conflict: bool,
    (size, locale): (SizeClass, Locale),
    send: impl Fn(&mut S, SyncAct) + Copy + 'static,
) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    let (word, tone, next) = if conflict {
        (
            W::Conflict.text(locale),
            ChipTone::Warning,
            W::NextConflict.text(locale),
        )
    } else {
        (
            W::NotSynced.text(locale),
            ChipTone::Danger,
            W::NextSync.text(locale),
        )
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
        let (label, intent): (&str, SyncAct) = if conflict {
            (W::Resolve.text(locale), SyncAct::Resolve(id))
        } else {
            (W::RetrySync.text(locale), SyncAct::Retry)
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
