//! What the transcript says about its stream above the rows it keeps: a
//! dropped stream being followed again (with the attempt), a stream paused
//! while the app is in the background, and one that ended failed (with its
//! cause and Try again). A session the instance refused to open says so in
//! the info tone with no retry, since a retry would be refused the same way.
//! A session read offline with nothing kept says only that it is offline:
//! what was saved and what waits to send is the offline notice's, in the
//! composer's place.

use systemprompt_ui_components::notice::{Callout, CalloutTone, InlineNotice};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, LiveRegion, col};

use super::state::Load;
use super::strings::{self, TranscriptWords as W, explain};
use super::{Dispatch, TranscriptIntent};
use systemprompt_ui_components::locale::{Catalogue, Locale};

use crate::governance::muted_line;

fn column(t: &Tokens, key: &str, line: El) -> El {
    col()
        .key(key.to_owned())
        .w_full()
        .px(t.layout.space.sm)
        .child(line)
}

pub(super) fn strip<S: 'static>(
    t: &Tokens,
    (l, load): (Locale, &Load),
    size: SizeClass,
    send: Dispatch<S>,
) -> Option<El> {
    let line = match load {
        Load::Reconnecting { attempt } => {
            let words = strings::reconnecting(l, *attempt);
            muted_line(t, "stream-reconnecting", &words, size)
                .busy(true)
                .live_region(LiveRegion::Polite)
        },
        Load::Paused => muted_line(t, "stream-paused", W::Paused.text(l), size),
        Load::Interrupted { cause } => {
            InlineNotice::new("stream-failed", explain(cause, W::NextStream.text(l)))
                .size_class(size)
                .action(W::RetryLoad.text(l), move |state: &mut S| {
                    send(state, TranscriptIntent::RetryLoad);
                })
                .build(t)
                .live_region(LiveRegion::Assertive)
        },
        _ => return None,
    };
    Some(column(t, "transcript-stream-column", line))
}

pub(super) fn refused(t: &Tokens, (l, cause): (Locale, &str), size: SizeClass) -> El {
    let callout = Callout::new(
        "transcript-refused",
        CalloutTone::Info,
        W::RefusedOpen.text(l),
        cause.to_owned(),
    )
    .next_step(W::NextRefused.text(l))
    .size_class(size)
    .build(t)
    .live_region(LiveRegion::Polite);
    col()
        .key("transcript-refused-column")
        .w_full()
        .grow(1.0)
        .justify_center()
        .px(t.layout.space.sm)
        .child(callout)
}

pub(super) fn offline(t: &Tokens, l: Locale, size: SizeClass) -> El {
    let words = explain(W::OfflineTitle.text(l), W::Offline.text(l));
    col()
        .key("transcript-offline")
        .w_full()
        .grow(1.0)
        .justify_center()
        .child(column(
            t,
            "transcript-offline-column",
            muted_line(t, "offline", &words, size).live_region(LiveRegion::Polite),
        ))
}
