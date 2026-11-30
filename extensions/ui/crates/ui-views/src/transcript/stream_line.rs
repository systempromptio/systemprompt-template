//! What the transcript says about its stream above the rows it keeps: a
//! dropped stream being followed again (with the attempt), a stream paused
//! while the app is in the background, and one that ended failed (with its
//! cause and Try again). A session the instance refused to open says so in
//! the info tone with no retry, since a retry would be refused the same way.

use systemprompt_ui_components::notice::{Callout, CalloutTone, InlineNotice};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, LiveRegion, col};

use super::state::Load;
use super::{Dispatch, TranscriptIntent, strings};
use crate::governance::muted_line;

fn column(t: &Tokens, key: &str, line: El) -> El {
    col()
        .key(key.to_owned())
        .w_full()
        .px(t.layout.space.sm)
        .child(line)
}

/// The one line over the rows for a stream that is not live, if any.
pub(super) fn strip<S: 'static>(
    t: &Tokens,
    load: &Load,
    size: SizeClass,
    send: Dispatch<S>,
) -> Option<El> {
    let line = match load {
        Load::Reconnecting { attempt } => {
            let words = strings::reconnecting(*attempt);
            muted_line(t, "stream-reconnecting", &words, size)
                .busy(true)
                .live_region(LiveRegion::Polite)
        },
        Load::Paused => muted_line(t, "stream-paused", strings::PAUSED, size),
        Load::Interrupted { cause } => InlineNotice::new(
            "stream-failed",
            strings::explain(cause, strings::NEXT_STREAM),
        )
        .size_class(size)
        .action(strings::RETRY_LOAD, move |state: &mut S| {
            send(state, TranscriptIntent::RetryLoad);
        })
        .build(t)
        .live_region(LiveRegion::Assertive),
        _ => return None,
    };
    Some(column(t, "transcript-stream-column", line))
}

/// A session the instance refused to open: what it said, in the info tone.
pub(super) fn refused(t: &Tokens, cause: &str, size: SizeClass) -> El {
    let callout = Callout::new(
        "transcript-refused",
        CalloutTone::Info,
        strings::REFUSED_OPEN,
        cause.to_owned(),
    )
    .next_step(strings::NEXT_REFUSED)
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
