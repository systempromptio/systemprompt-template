//! The thread's foot: the turn budget with its Continue, a failed send's
//! cause, and for a reader the Join step, otherwise the composer.

use systemprompt_ui_components::button::ButtonKind;
use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, TextEdit, row};

use super::common::action;
use super::messages_composer::composer;
use super::messages_thread::problem_word;
use super::strings::{BizWords as W, say, word};
use super::{MessagesHost, MessagesIntent, ThreadAccess, ThreadView};
use crate::governance::muted_line;

#[expect(
    clippy::too_many_lines,
    reason = "one element tree or match, read top to bottom"
)]
pub(super) fn foot<S: 'static>(
    t: &Tokens,
    (thread, l): (&ThreadView, Locale),
    (draft, host): (&TextEdit, MessagesHost<S>),
    size: SizeClass,
) -> Vec<El> {
    let send = host.send;
    let s = &t.layout.space;
    let mut out = Vec::new();
    if !thread.known || thread.problem.is_some() {
        return out;
    }
    if thread.thinking {
        out.push(muted_line(
            t,
            "thread-thinking",
            &say(l, W::AgentThinking, &[("name", thread.title.as_str())]),
            size,
        ));
    }
    if let Some(turns) = thread.turns {
        let count = turns.left.to_string();
        let continue_step = (turns.spent && thread.can_refill).then(|| {
            action(
                t,
                ("thread-continue", word(l, W::Continue)),
                (ButtonKind::Secondary, false),
                send,
                MessagesIntent::Continue,
                size,
            )
        });
        out.push(
            row()
                .key("thread-turns")
                .w_full()
                .gap(s.sm)
                .center_y()
                .child(muted_line(
                    t,
                    "thread-turns-left",
                    &say(l, W::TurnsLeft, &[("count", count.as_str())]),
                    size,
                ))
                .children(continue_step),
        );
    }
    if let Some(problem) = thread.failed {
        out.push(muted_line(
            t,
            "thread-failed",
            word(l, problem_word(problem)),
            size,
        ));
    }
    match thread.access {
        ThreadAccess::Reader => {
            let join = (!thread.id.0.is_empty()).then(|| {
                action(
                    t,
                    ("thread-join", word(l, W::Join)),
                    (ButtonKind::Primary, false),
                    send,
                    MessagesIntent::Join(thread.id.clone()),
                    size,
                )
            });
            out.push(
                row()
                    .key("thread-reader")
                    .w_full()
                    .gap(s.sm)
                    .center_y()
                    .child(muted_line(
                        t,
                        "thread-reader-notice",
                        word(l, W::ReaderNotice),
                        size,
                    ))
                    .child(row().grow(1.0))
                    .children(join),
            );
        },
        ThreadAccess::Member => out.push(composer(t, (thread, l), draft, host, size)),
    }
    out
}
