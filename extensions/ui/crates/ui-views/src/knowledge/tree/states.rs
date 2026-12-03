//! The states a knowledge view shows instead of its content: the skeleton
//! while the first read runs, the strip while offline, and the callouts for
//! a refusal and a failure, each with its way out. Search draws them too.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::notice::{Callout, CalloutTone, ConnectionStrip};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::skeleton::{RowKind, skeleton_list};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col};

use crate::governance::touch_height;

use crate::knowledge::model::KnowledgeRead;
use crate::knowledge::strings::{KnowledgeWords as W, one};

// Why: a skeleton of a few rows says the list is coming without promising
// its length.
const SKELETON_ROWS: usize = 5;

// Why: the retry under a state as a button of its own, in its touch-sized
// box at Compact, which the callout's and the strip's own actions are not.
fn again<S: 'static>(
    t: &Tokens,
    (prefix, locale, size): (&str, Locale, SizeClass),
    retry: impl Fn(&mut S) + 'static,
) -> El {
    ButtonProps::new(format!("{prefix}-retry"), W::Retry.text(locale))
        .kind(ButtonKind::Secondary)
        .view(t, retry)
        .min_h(touch_height(t, size))
}

// Why: the state that replaces the content, or none where the content
// draws (ready, and offline over what already loaded, under its strip).
pub(crate) fn blocking<S: 'static, R: Fn(&mut S) + Clone + 'static>(
    t: &Tokens,
    (read, has_content): (&KnowledgeRead, bool),
    (locale, size): (Locale, SizeClass),
    (prefix, retry): (&str, R),
) -> Option<El> {
    let callout = |key: &str, tone, title: W, cause: String, next: W| {
        col()
            .key(format!("{prefix}-{key}"))
            .w_full()
            .gap(t.layout.space.sm)
            .child(
                Callout::new(
                    format!("{prefix}-{key}-notice"),
                    tone,
                    title.text(locale),
                    cause,
                )
                .next_step(next.text(locale))
                .size_class(size)
                .build(t),
            )
            .child(again(t, (prefix, locale, size), retry.clone()))
    };
    match read {
        KnowledgeRead::Ready => None,
        KnowledgeRead::Loading | KnowledgeRead::Offline { .. } if has_content => None,
        KnowledgeRead::Loading => Some(
            skeleton_list(
                t,
                format!("{prefix}-loading"),
                W::Loading.text(locale),
                RowKind::default(),
                SKELETON_ROWS,
            )
            .busy(true),
        ),
        KnowledgeRead::Offline { .. } => Some(callout(
            "offline",
            CalloutTone::Warning,
            W::OfflineTitle,
            W::Offline.text(locale).to_owned(),
            W::NextOffline,
        )),
        KnowledgeRead::Denied { rule } => {
            let cause = rule.as_ref().map_or_else(
                || W::Denied.text(locale).to_owned(),
                |rule| one(W::DeniedRule, locale, ("rule", rule)),
            );
            Some(callout(
                "denied",
                CalloutTone::Info,
                W::DeniedTitle,
                cause,
                W::NextDenied,
            ))
        },
        KnowledgeRead::Failed { cause } => Some(callout(
            "load-failed",
            CalloutTone::Danger,
            W::FailedTitle,
            cause.clone(),
            W::NextFailed,
        )),
    }
}

// Why: offline over content already read, the amber strip on top says so
// and offers the retry.
pub(crate) fn strip<S: 'static>(
    t: &Tokens,
    read: &KnowledgeRead,
    (locale, size): (Locale, SizeClass),
    retry: impl Fn(&mut S) + 'static,
) -> Option<El> {
    let KnowledgeRead::Offline { saved } = read else {
        return None;
    };
    let mut strip = ConnectionStrip::new(W::Offline.text(locale)).size_class(size);
    if let Some(saved) = saved {
        strip = strip.saved(saved.clone());
    }
    Some(
        col()
            .w_full()
            .gap(t.layout.space.xs)
            .child(strip.build(t))
            .child(again(t, ("knowledge-offline", locale, size), retry)),
    )
}
