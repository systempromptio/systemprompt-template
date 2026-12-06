//! In-app toasts for events that land while the app is open: each notice
//! becomes a kit toast with an Open action, the queue shows a few at a time
//! and expires them, and the region is a polite live region so each one is
//! announced once as it arrives.

use systemprompt_ui_components::feedback::Tone;
use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::El;
use systemprompt_ui_components::toast::{ToastQueue, ToastSpec};

use super::strings::{self as said, NoticeWords as W, word};
use super::{ArrivalSummary, Notice, Subject};

// Why: a toast stays long enough to read a title and a line at a calm pace
// and leaves on its own; the inbox keeps it after it goes.
const SECONDS: f64 = 6.0;

#[must_use]
pub fn notice_toast_in(notice: &Notice, locale: Locale) -> ToastSpec {
    let tone = match notice.subject {
        Subject::Approval(_) => Tone::Warning,
        Subject::Session(_) | Subject::Document(_) | Subject::Feed => Tone::Info,
    };
    ToastSpec::new(tone, notice.title.clone())
        .description(notice.body.clone())
        .undo(word(locale, W::Open))
        .timeout(SECONDS)
}

// Why: one toast speaks for a burst of arrivals; Open goes to the inbox.
#[must_use]
pub fn summary_toast_in(summary: &ArrivalSummary, locale: Locale) -> ToastSpec {
    let spec = ToastSpec::new(Tone::Info, said::summary_title(locale, summary))
        .undo(word(locale, W::Open))
        .timeout(SECONDS);
    match summary.source {
        Some(source) => spec.description(word(locale, said::source(source))),
        None => spec,
    }
}

pub fn toasts<S: 'static>(
    t: &Tokens,
    queue: &ToastQueue,
    access: fn(&mut S) -> &mut ToastQueue,
    open: fn(&mut S, u64),
) -> El {
    toasts_in(t, queue, access, open, Locale::En)
}

// Why: the queue's action slot carries Open; the host maps the toast's id
// back to its notice and opens it as the inbox row would.
pub fn toasts_in<S: 'static>(
    t: &Tokens,
    queue: &ToastQueue,
    access: fn(&mut S) -> &mut ToastQueue,
    open: fn(&mut S, u64),
    locale: Locale,
) -> El {
    queue.view(t, word(locale, W::Toasts), access, open)
}
