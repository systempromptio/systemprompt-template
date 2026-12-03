//! The states the list and the detail share besides their content: loading
//! as skeleton rows at the row's own height, a read that failed, a refusal
//! by policy, offline as one notice over what was last synced, and an empty
//! or narrowed list as one muted line.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_components::notice::{Callout, CalloutTone, InlineNotice};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::skeleton::Skeleton;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, row};

use crate::governance::{muted_line, touch_height, two_line_height};
use crate::scheduled::model::ScheduledLoad;
use crate::scheduled::strings::{ScheduledWords as W, word};
use crate::scheduled::{Dispatch, ScheduledIntent};

const SKELETON_ROWS: usize = 4;

pub(crate) fn loading(t: &Tokens, key: &str, (size, l): (SizeClass, Locale)) -> El {
    let words = word(l, W::Loading);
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
                word(l, W::FailedTitle),
                cause,
            )
            .next_step(word(l, W::FailedNext))
            .size_class(size)
            .build(t)
            .child(
                row().key("scheduled-retry-row").child(
                    ButtonProps::new("scheduled-retry", word(l, W::Retry))
                        .kind(ButtonKind::Secondary)
                        .view(t, move |s: &mut S| send(s, ScheduledIntent::Retry))
                        .min_h(touch_height(t, size)),
                ),
            ),
        ),
        ScheduledLoad::Refused { reason } => Some(
            Callout::new(
                "scheduled-refused",
                CalloutTone::Warning,
                word(l, W::RefusedTitle),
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
        InlineNotice::new("scheduled-offline", word(l, W::Offline))
            .size_class(size)
            .build(t)
    })
}

// A list with no tasks at all is this line and the way to make the first,
// with no head over a table that has no rows.
pub(crate) fn empty<S: 'static>(
    t: &Tokens,
    (size, l): (SizeClass, Locale),
    send: Dispatch<S>,
) -> El {
    col()
        .key("scheduled-empty-state")
        .w_full()
        .gap(t.layout.space.sm)
        .child(muted_line(t, "scheduled-empty", word(l, W::Empty), size))
        .child(
            row().child(
                ButtonProps::new("scheduled-empty-new", word(l, W::NewTask))
                    .kind(ButtonKind::Secondary)
                    .view(t, move |s: &mut S| send(s, ScheduledIntent::NewTask))
                    .min_h(touch_height(t, size)),
            ),
        )
}
