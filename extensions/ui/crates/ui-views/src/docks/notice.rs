//! A notice in the composer's place. Sign-in expired asks the person to
//! sign in again. No connection says what is saved and what waits to send,
//! offers Retry, and Keep writing, which lowers it to one line over the
//! composer so drafting goes on. A failed send gives the cause and offers
//! Retry (the primary), Edit draft and Discard.

use systemprompt_ui_components::dock_frame::FrameActionKind;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::El;
use systemprompt_ui_components::typography;

use super::frame::{Held, act, hint};
use super::request_notice::{Attempt, DockNotice, NoticeKind, SendFailure};
use super::strings::{self, DockWords as W};
use super::{DockHost, DockIntent};
use crate::transcript::explain;
use systemprompt_ui_components::locale::{Catalogue, Locale};

fn line(t: &Tokens, size: SizeClass, key: &str, words: String) -> El {
    typography::body(t, size, words)
        .key(key.to_owned())
        .wrap()
        .w_full()
}

pub(super) fn title(l: Locale, notice: &DockNotice) -> &'static str {
    match notice {
        DockNotice::SignInExpired { .. } => W::SignInTitle.text(l),
        DockNotice::Offline { .. } => W::OfflineTitle.text(l),
        DockNotice::SendFailed(_) => W::SendFailedTitle.text(l),
    }
}

fn retry<S: 'static>(
    kind: NoticeKind,
    attempt: Attempt,
    name: &str,
    host: DockHost<S>,
    held: &mut Held,
) {
    let l = held.locale;
    let retrying = attempt == Attempt::Retrying;
    let label = if retrying {
        W::Retrying.text(l)
    } else {
        W::Retry.text(l)
    };
    held.actions.push(
        act(
            format!("retry-{}", kind.id()),
            label,
            FrameActionKind::Primary,
            host,
            DockIntent::Retry(kind),
        )
        .name(name)
        .keys("Enter")
        .busy(retrying),
    );
    held.hints.push(hint("Enter", W::Retry.text(l)));
    held.busy = retrying;
}

#[expect(
    clippy::too_many_lines,
    reason = "one element tree or match, read top to bottom"
)]
pub(super) fn held<S: 'static>(
    (t, l): (&Tokens, Locale),
    notice: &DockNotice,
    size: SizeClass,
    host: DockHost<S>,
) -> Held {
    let mut held = Held::new(l, title(l, notice));
    match notice {
        DockNotice::SignInExpired { instance } => {
            held.body.push(line(
                t,
                size,
                "notice-sign-in-body",
                strings::sign_in_body(l, instance.as_deref()),
            ));
            held.actions.push(
                act(
                    "notice-sign-in",
                    W::SignIn.text(l),
                    FrameActionKind::Primary,
                    host,
                    DockIntent::SignIn,
                )
                .keys("Enter"),
            );
            held.hints.push(hint("Enter", W::SignIn.text(l)));
        },
        DockNotice::Offline {
            saved_at_ms,
            queued,
            attempt,
        } => {
            let saved = if saved_at_ms.is_some() {
                W::OfflineSaved.text(l)
            } else {
                W::OfflineUnsaved.text(l)
            };
            held.body
                .push(line(t, size, "notice-offline-saved", saved.to_owned()));
            if let Some(words) = strings::queued_actions(l, *queued) {
                held.body
                    .push(line(t, size, "notice-offline-queued", words));
            }
            retry(
                NoticeKind::Offline,
                *attempt,
                W::RetryConnection.text(l),
                host,
                &mut held,
            );
            held.actions.push(
                act(
                    "notice-keep-writing",
                    W::KeepWriting.text(l),
                    FrameActionKind::Quiet,
                    host,
                    DockIntent::Collapse,
                )
                .keys("Escape"),
            );
            held.hints.push(hint("Escape", W::KeepWriting.text(l)));
        },
        DockNotice::SendFailed(SendFailure { cause, attempt }) => {
            held.body.push(line(
                t,
                size,
                "notice-send-cause",
                explain(cause, W::NextSend.text(l)),
            ));
            retry(
                NoticeKind::SendFailed,
                *attempt,
                W::RetrySend.text(l),
                host,
                &mut held,
            );
            held.actions.push(
                act(
                    "notice-edit-draft",
                    W::EditDraft.text(l),
                    FrameActionKind::Secondary,
                    host,
                    DockIntent::EditDraft,
                )
                .disabled(*attempt == Attempt::Retrying),
            );
            held.actions.push(
                act(
                    "notice-discard",
                    W::Discard.text(l),
                    FrameActionKind::Quiet,
                    host,
                    DockIntent::DiscardDraft,
                )
                .name(W::DiscardDraft.text(l))
                .disabled(*attempt == Attempt::Retrying),
            );
        },
    }
    held
}

// Why: the one line a lowered notice keeps over the composer.
pub(super) fn lowered_words(l: Locale, notice: &DockNotice) -> String {
    match notice {
        DockNotice::Offline { queued, .. } => strings::lowered_offline(l, *queued),
        other => title(l, other).to_owned(),
    }
}
