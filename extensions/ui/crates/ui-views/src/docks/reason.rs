//! The deny-with-reason field: what the person types for the assistant to
//! do instead, sent with the deny.

use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::text_field::TextFieldProps;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, Key, KeyEvent, Tx};

use super::strings::DockWords as W;
use super::{DockHost, DockIntent};
use crate::transcript::{PendingApproval, RowRef};

// Why: a focused field keeps its keys from the dock's region, so the field
// answers both itself: Enter sends the deny with the reason, Escape backs
// out of the stage. A held Enter never decides.
pub(super) fn reason<S: 'static>(
    t: &Tokens,
    l: Locale,
    a: &PendingApproval,
    host: DockHost<S>,
) -> El {
    let (lens, send) = (host.state, host.send);
    let (edit_call, key_call, submit_call) = (a.call.clone(), a.call.clone(), a.call.clone());
    TextFieldProps::new(format!("dock-reason-{}", a.call), W::Reason.text(l))
        .labelless()
        .autofocus()
        .placeholder(W::ReasonPlaceholder.text(l))
        .disabled(a.phase.in_flight())
        .view_with(
            t,
            &a.reason,
            move |state: &mut S| lens(state).text_mut(&edit_call),
            move |input| {
                input
                    .on_key(move |state: &mut S, ev: &KeyEvent, tx: &mut Tx| {
                        let row = RowRef(key_call.clone());
                        match ev.key {
                            Key::Escape => send(state, DockIntent::CancelReason(row)),
                            Key::Enter if tx.key_repeat() => {},
                            Key::Enter => {
                                let feedback = lens(state)
                                    .approval(&key_call)
                                    .and_then(PendingApproval::feedback);
                                send(state, DockIntent::Deny { row, feedback });
                            },
                            _ => return false,
                        }
                        true
                    })
                    // Why: a single-line field takes Return as its submit, so the
                    // key handler never sees it; the submit sends the denial.
                    .on_submit(move |state: &mut S, tx: &mut Tx| {
                        if tx.key_repeat() {
                            return;
                        }
                        let feedback = lens(state)
                            .approval(&submit_call)
                            .and_then(PendingApproval::feedback);
                        let row = RowRef(submit_call.clone());
                        send(state, DockIntent::Deny { row, feedback });
                    })
            },
        )
}
