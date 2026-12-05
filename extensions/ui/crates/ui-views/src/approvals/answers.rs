//! The answers under a waiting request: Allow, the host's lasting allow and
//! Deny, the reason stage of a denial, and the second confirmation of an
//! allow that widens the sandbox. An answer in flight is drawn on its own
//! button with the others waiting.

use systemprompt_ui_components::button::ButtonKind;
use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_components::notice::{Callout, CalloutTone};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::text_field::TextFieldProps;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, TextEdit};
use systemprompt_ui_sections::approvals::Verdict;

use super::strings::{self, ApprovalWords as W, word};
use super::{ApprovalsHost, ApprovalsIntent, Dispatch, WaitingRequest};
use crate::compact::Action;

type Cx = (SizeClass, Locale);

fn call<S: 'static>(send: Dispatch<S>, intent: ApprovalsIntent) -> impl Fn(&mut S) + 'static {
    move |state: &mut S| send(state, intent.clone())
}

fn widening_callout(t: &Tokens, waiting: &WaitingRequest, (size, l): Cx) -> Option<El> {
    let widening = waiting.request.widening.as_ref()?;
    Some(
        Callout::new(
            "widening",
            CalloutTone::Warning,
            word(l, W::WidensTitle),
            strings::grant(l, widening),
        )
        .next_step(word(l, W::WidensNext))
        .size_class(size)
        .build(t),
    )
}

/// The second confirmation of an allow that widens the sandbox: what it
/// grants, Confirm allow and Cancel.
pub fn widening_cards<S: 'static>(
    t: &Tokens,
    waiting: &WaitingRequest,
    cx: Cx,
    send: Dispatch<S>,
) -> Vec<El> {
    let (size, l) = cx;
    let call_id = waiting.request.call.clone();
    let mut out: Vec<El> = widening_callout(t, waiting, cx).into_iter().collect();
    out.push(
        Action {
            key: "confirm-allow",
            words: word(l, W::ConfirmAllow),
            kind: ButtonKind::Primary,
            busy: waiting.sending == Some(Verdict::Once),
            disabled: waiting.sending.is_some(),
        }
        .build(t, size, call(send, ApprovalsIntent::ConfirmWiden(call_id))),
    );
    out.push(
        Action {
            key: "cancel-allow",
            words: word(l, W::Cancel),
            kind: ButtonKind::Secondary,
            busy: false,
            disabled: false,
        }
        .build(t, size, call(send, ApprovalsIntent::CancelWiden)),
    );
    out
}

pub(super) fn reason_stage<S: 'static>(
    t: &Tokens,
    waiting: &WaitingRequest,
    reason: &TextEdit,
    (size, l): Cx,
    host: ApprovalsHost<S>,
) -> Vec<El> {
    let call_id = waiting.request.call.clone();
    let field = TextFieldProps::new("deny-reason", word(l, W::Reason))
        .placeholder(word(l, W::ReasonPlaceholder))
        .autofocus()
        .disabled(waiting.sending.is_some())
        .view(t, reason, host.reason);
    vec![
        field,
        Action {
            key: "send-deny",
            words: word(l, W::SendDeny),
            kind: ButtonKind::Danger,
            busy: waiting.sending == Some(Verdict::Deny),
            disabled: waiting.sending.is_some(),
        }
        .build(t, size, call(host.send, ApprovalsIntent::Deny(call_id))),
        Action {
            key: "cancel-reason",
            words: word(l, W::Cancel),
            kind: ButtonKind::Ghost,
            busy: false,
            disabled: false,
        }
        .build(t, size, call(host.send, ApprovalsIntent::CancelReason)),
    ]
}

pub(super) fn answers<S: 'static>(
    t: &Tokens,
    waiting: &WaitingRequest,
    (size, l): Cx,
    send: Dispatch<S>,
) -> Vec<El> {
    let call_id = &waiting.request.call;
    let flying = |verdict: Verdict| waiting.sending == Some(verdict);
    let busy = waiting.sending.is_some();
    let action = |key: &'static str, words: W, kind: ButtonKind, verdict: Option<Verdict>| Action {
        key,
        words: word(l, words),
        kind,
        busy: verdict.is_some_and(flying),
        disabled: busy,
    };
    let mut out = vec![
        action("allow", W::Allow, ButtonKind::Primary, Some(Verdict::Once)).build(
            t,
            size,
            call(send, ApprovalsIntent::Allow(call_id.clone())),
        ),
    ];
    if waiting.request.widening.is_none() && waiting.request.lasting_offered {
        out.push(
            action(
                "allow-lasting",
                strings::lasting(waiting.lasting),
                ButtonKind::Secondary,
                Some(Verdict::Lasting),
            )
            .build(
                t,
                size,
                call(send, ApprovalsIntent::AllowLasting(call_id.clone())),
            ),
        );
    }
    out.push(
        action("deny", W::Deny, ButtonKind::Secondary, Some(Verdict::Deny)).build(
            t,
            size,
            call(send, ApprovalsIntent::Deny(call_id.clone())),
        ),
    );
    out.push(
        action(
            "deny-with-reason",
            W::DenyWithReason,
            ButtonKind::Ghost,
            None,
        )
        .build(
            t,
            size,
            call(send, ApprovalsIntent::OpenReason(call_id.clone())),
        ),
    );
    out
}
