//! The states the list and the detail share besides their content: loading
//! as skeleton rows at the row's own height, a read that failed, a refusal
//! by policy, offline as one notice over what was last synced, and an empty
//! or narrowed list as one muted line.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::empty_state::EmptyState;
use systemprompt_ui_components::glyphs;
use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_components::notice::{Callout, CalloutTone, InlineNotice};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::skeleton::Skeleton;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, row};

use crate::governance::{muted_line, touch_height, two_line_height};
use crate::scheduled::model::ScheduledLoad;
use crate::scheduled::strings::{ScheduledWords as W, word, word_at};
use crate::scheduled::{Dispatch, ScheduledIntent};

const SKELETON_ROWS: usize = 4;

pub(crate) fn loading(t: &Tokens, key: &str, (size, l): (SizeClass, Locale)) -> El {
    let words = word_at(l, size, W::Loading);
    col()
        .key(key.to_owned())
        .role("status")
        .label(words)
        .busy(true)
        .w_full()
        .children((0..SKELETON_ROWS).map(|i| {
            row()
                .key(format!("{key}-row-{i}"))
                .w_full()
                .min_h(two_line_height(t, size))
                .center_y()
                .a11y_hidden()
                .child(Skeleton::new(format!("{key}-line-{i}"), words).build(t))
        }))
}

// Why: a failed read and a refusal are the kit's callout, the failure with
// Try again, the refusal with the reason policy gave and who to ask.
pub(crate) fn blocked<S: 'static>(
    t: &Tokens,
    load: &ScheduledLoad,
    (size, l): (SizeClass, Locale),
    send: Dispatch<S>,
) -> Option<El> {
    match load {
        ScheduledLoad::Failed { cause } => Some(
            Callout::new(
                "scheduled-failed",
                CalloutTone::Danger,
                word_at(l, size, W::FailedTitle),
                cause,
            )
            .size_class(size)
            .action_keyed(
                "scheduled-retry",
                ButtonKind::Secondary,
                word(l, W::Retry),
                move |s: &mut S| send(s, ScheduledIntent::Retry),
            )
            .build(t),
        ),
        ScheduledLoad::Refused { reason } => Some(
            Callout::new(
                "scheduled-refused",
                CalloutTone::Warning,
                word_at(l, size, W::RefusedTitle),
                reason,
            )
            .next_step(word(l, W::RefusedNext))
            .size_class(size)
            .build(t),
        ),
        _ => None,
    }
}

pub(crate) fn offline(
    t: &Tokens,
    load: &ScheduledLoad,
    (size, l): (SizeClass, Locale),
) -> Option<El> {
    (*load == ScheduledLoad::Offline).then(|| {
        InlineNotice::new("scheduled-offline", word_at(l, size, W::Offline))
            .size_class(size)
            .build(t)
    })
}

pub(crate) fn empty<S: 'static>(
    t: &Tokens,
    (size, l): (SizeClass, Locale),
    send: Dispatch<S>,
) -> El {
    let new = |kind| {
        ButtonProps::new("scheduled-empty-new", word_at(l, size, W::NewTask))
            .kind(kind)
            .view(t, move |s: &mut S| send(s, ScheduledIntent::NewTask))
            .min_h(touch_height(t, size))
    };
    let state = col()
        .key("scheduled-empty-state")
        .w_full()
        .gap(t.layout.space.sm);
    // Why: a Compact page with nothing on it is the one headed block every
    // empty list shows, its way forward centred under it.
    if size.is_compact() {
        return state
            .child(
                EmptyState::new("scheduled-empty", String::new())
                    .headed(&glyphs::CLOCK, word_at(l, size, W::Empty))
                    .build(t),
            )
            .child(
                row()
                    .w_full()
                    .justify_center()
                    .child(new(ButtonKind::Secondary)),
            );
    }
    state
        .child(muted_line(
            t,
            "scheduled-empty",
            word_at(l, size, W::Empty),
            size,
        ))
        .child(row().child(new(ButtonKind::Secondary)))
}
