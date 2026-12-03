//! The answer under a proposal's card: Accept and Reject, a conflict or
//! failure line under them, and the browser fallback for a credential the
//! server will not let review.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps, ButtonSize};
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, row, text};
use systemprompt_ui_components::typography::TextRole;

use super::proposal_model::{ProposalCard, ProposalState};
use super::strings::DriveWords as W;
use super::{Dispatch, DriveIntent, strings};
use crate::frame::SizeClass;
use crate::transcript::RowRef;

fn note(t: &Tokens, key: String, line: &'static str, size: SizeClass) -> El {
    text(line)
        .key(key)
        .font(TextRole::Meta.style(t, size))
        .color(t.kit.c.text_muted)
        .wrap()
        .w_full()
}

fn reason(t: &Tokens, key: String, line: String, size: SizeClass) -> El {
    text(line)
        .key(key)
        .font(TextRole::Meta.style(t, size))
        .color(t.kit.c.text_base)
        .wrap()
        .w_full()
}

// Why: a refused review falls back to the one place it can be done, the
// browser, where the person is signed in as themselves, and says why.
fn browser<S: 'static>(
    t: &Tokens,
    card: &ProposalCard,
    document: &str,
    (size, locale): (SizeClass, Locale),
    send: Dispatch<S>,
) -> El {
    let s = &t.layout.space;
    let document = document.to_owned();
    let open = ButtonProps::new(
        format!("proposal-review-{}", card.id),
        W::ReviewInBrowser.text(locale),
    )
    .kind(ButtonKind::Primary)
    .size(ButtonSize::Small)
    .view(t, move |state: &mut S| {
        send(
            state,
            DriveIntent::ReviewInBrowser(RowRef(document.clone())),
        );
    })
    .label(strings::review_from(locale, &card.author))
    .min_h(crate::look::hit(t, size));
    col()
        .key("proposal-actions")
        .w_full()
        .gap(s.xs)
        .child(open)
        .child(note(
            t,
            format!("proposal-where-{}", card.id),
            W::ReviewWhere.text(locale),
            size,
        ))
}

fn answer<S: 'static>(
    t: &Tokens,
    (key, word, label, kind): (String, W, String, ButtonKind),
    (busy, size): (bool, SizeClass),
    (send, intent): (Dispatch<S>, DriveIntent),
    locale: Locale,
) -> El {
    ButtonProps::new(key, word.text(locale))
        .kind(kind)
        .size(ButtonSize::Small)
        .disabled(busy)
        .view(t, move |state: &mut S| send(state, intent.clone()))
        .label(label)
        .min_h(crate::look::hit(t, size))
}

// Why: Accept and Reject answer the proposal as the person the host
// designates; a refusal, a conflict and a failure keep both buttons so the
// person can try again, and a refused credential falls to the browser.
pub(super) fn review<S: 'static>(
    t: &Tokens,
    card: &ProposalCard,
    document: &str,
    (size, locale): (SizeClass, Locale),
    send: Dispatch<S>,
) -> El {
    if card.state == ProposalState::Refused {
        return browser(t, card, document, (size, locale), send);
    }
    let s = &t.layout.space;
    let id = RowRef(card.id.to_string());
    let busy = card.state.busy();
    let accept = answer(
        t,
        (
            format!("proposal-accept-{}", card.id),
            W::Accept,
            strings::accept_from(locale, &card.author),
            ButtonKind::Primary,
        ),
        (busy, size),
        (send, DriveIntent::AcceptProposal(id.clone())),
        locale,
    );
    let reject = answer(
        t,
        (
            format!("proposal-reject-{}", card.id),
            W::Reject,
            strings::reject_from(locale, &card.author),
            ButtonKind::Secondary,
        ),
        (busy, size),
        (send, DriveIntent::RejectProposal(id)),
        locale,
    );
    let mut actions = col().key("proposal-actions").w_full().gap(s.xs).child(
        row()
            .key("proposal-answers")
            .w_full()
            .gap(s.xs)
            .child(accept)
            .child(reject),
    );
    if let ProposalState::Conflict { reason } | ProposalState::Failed { reason } = &card.state {
        actions = actions.child(reason_line(t, card, reason, size));
    }
    actions
}

fn reason_line(t: &Tokens, card: &ProposalCard, why: &str, size: SizeClass) -> El {
    reason(
        t,
        format!("proposal-reason-{}", card.id),
        why.to_owned(),
        size,
    )
}
