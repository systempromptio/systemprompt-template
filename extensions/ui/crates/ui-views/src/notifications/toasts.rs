//! In-app toasts for events that land while the app is open: each notice
//! becomes a kit toast with an Open action, the queue shows a few at a time
//! and expires them, and the region is a polite live region so each one is
//! announced once as it arrives.

use systemprompt_ui_components::feedback::Tone;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::El;
use systemprompt_ui_components::toast::{ToastQueue, ToastSpec};

use super::{Notice, Subject, strings};

// Why: a toast stays long enough to read a title and a line at a calm pace
// and leaves on its own; the inbox keeps it after it goes.
const SECONDS: f64 = 6.0;

#[must_use]
pub fn notice_toast(notice: &Notice) -> ToastSpec {
    let tone = match notice.subject {
        Subject::Approval(_) => Tone::Warning,
        Subject::Session(_) | Subject::Document(_) | Subject::Feed => Tone::Info,
    };
    ToastSpec::new(tone, notice.title.clone())
        .description(notice.body.clone())
        .undo(strings::OPEN)
        .timeout(SECONDS)
}

// Why: the queue's action slot carries Open; the host maps the toast's id
// back to its notice and opens it as the inbox row would.
pub fn toasts<S: 'static>(
    t: &Tokens,
    queue: &ToastQueue,
    access: fn(&mut S) -> &mut ToastQueue,
    open: fn(&mut S, u64),
) -> El {
    queue.view(t, strings::TOASTS, access, open)
}
