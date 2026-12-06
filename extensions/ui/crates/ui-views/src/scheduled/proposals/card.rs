//! The routine proposal card: its title and note, the body, then by stage
//! the actions (Reject with a reason, Edit first, Accept), the edit fields,
//! the reason field, the failure with the actions again, or the settled
//! record once accepted or rejected.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps, ButtonSize};
use systemprompt_ui_components::locale::Catalogue;
use systemprompt_ui_components::notice::InlineNotice;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::text_field::TextFieldProps;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, LiveRegion, TextEdit, col, row};
use systemprompt_ui_components::typography;

use super::parts::{Send, body, ghost, kind_words};
use super::words::ProposalWords as W;
use super::{ProposalStage, RoutineProposal, RoutineProposalIntent as I};

/// The card's text fields, lent each frame, and where its presses go.
#[derive(Debug)]
pub struct ProposalFields<'a, S> {
    pub name: &'a TextEdit,
    pub instructions: &'a TextEdit,
    pub reason: &'a TextEdit,
    pub name_lens: fn(&mut S) -> &mut TextEdit,
    pub instructions_lens: fn(&mut S) -> &mut TextEdit,
    pub reason_lens: fn(&mut S) -> &mut TextEdit,
    pub send: Send<S>,
}

fn strong<S: 'static>(
    t: &Tokens,
    (key, label, kind): (&str, &str, ButtonKind),
    (disabled, busy): (bool, bool),
    (send, intent): (Send<S>, I),
) -> El {
    ButtonProps::new(key.to_owned(), label.to_owned())
        .kind(kind)
        .size(ButtonSize::Small)
        .disabled(disabled || busy)
        .busy(busy)
        .view(t, move |s: &mut S| send(s, intent.clone()))
}

fn actions<S: 'static>(t: &Tokens, card: &RoutineProposal, send: Send<S>) -> El {
    let l = card.locale;
    let busy = card.stage == ProposalStage::Sending;
    let id = card.id.clone();
    let accept = kind_words(card.kind).2;
    let mut line = row()
        .key("routine-proposal-actions")
        .w_full()
        .gap(t.layout.space.xs)
        .flex_wrap()
        .justify_end()
        .child(ghost(
            t,
            ("routine-proposal-reason", W::RejectReason.text(l)),
            busy,
            (send, I::OpenReject(id.clone())),
        ))
        .child(strong(
            t,
            (
                "routine-proposal-reject",
                W::Reject.text(l),
                ButtonKind::Secondary,
            ),
            (busy, false),
            (send, I::reject(id.clone())),
        ));
    if card.kind.editable() {
        line = line.child(ghost(
            t,
            ("routine-proposal-edit", W::Edit.text(l)),
            busy,
            (send, I::Edit(id.clone())),
        ));
    }
    let kind = if card.kind == super::ProposalKind::Delete {
        ButtonKind::Danger
    } else {
        ButtonKind::Primary
    };
    line.child(strong(
        t,
        ("routine-proposal-accept", accept.text(l), kind),
        (card.stage == ProposalStage::CloudWaiting, busy),
        (send, I::Accept(id)),
    ))
}

fn editing<S: 'static>(t: &Tokens, card: &RoutineProposal, fields: &ProposalFields<'_, S>) -> El {
    let l = card.locale;
    let id = card.id.clone();
    let send = fields.send;
    col()
        .key("routine-proposal-edit-stage")
        .role("form")
        .label(W::Edit.text(l))
        .w_full()
        .gap(t.layout.space.xs)
        .child(
            TextFieldProps::new("routine-proposal-name", W::Name.text(l))
                .autofocus()
                .view(t, fields.name, fields.name_lens),
        )
        .child(
            TextFieldProps::new(
                "routine-proposal-instructions-field",
                W::Instructions.text(l),
            )
            .view(t, fields.instructions, fields.instructions_lens),
        )
        .child(
            row()
                .w_full()
                .gap(t.layout.space.xs)
                .justify_end()
                .child(ghost(
                    t,
                    ("routine-proposal-edit-cancel", W::DoneEditing.text(l)),
                    false,
                    (send, I::CancelEdit(id.clone())),
                ))
                .child(strong(
                    t,
                    (
                        "routine-proposal-edit-accept",
                        kind_words(card.kind).2.text(l),
                        ButtonKind::Primary,
                    ),
                    (false, false),
                    (send, I::Accept(id)),
                )),
        )
}

fn rejecting<S: 'static>(t: &Tokens, card: &RoutineProposal, fields: &ProposalFields<'_, S>) -> El {
    let l = card.locale;
    let send = fields.send;
    let typed = fields.reason.text.trim();
    let reason = (!typed.is_empty()).then(|| typed.to_owned());
    let (keep, row_ref) = (card.id.clone(), card.id.clone());
    col()
        .key("routine-proposal-reason-stage")
        .w_full()
        .gap(t.layout.space.xs)
        .child(
            TextFieldProps::new("routine-proposal-reason-field", W::Reason.text(l))
                .placeholder(W::ReasonHint.text(l))
                .autofocus()
                .view(t, fields.reason, fields.reason_lens),
        )
        .child(
            row()
                .w_full()
                .gap(t.layout.space.xs)
                .justify_end()
                .child(ghost(
                    t,
                    ("routine-proposal-reason-cancel", W::Cancel.text(l)),
                    false,
                    (send, I::CancelReject(keep)),
                ))
                .child(strong(
                    t,
                    (
                        "routine-proposal-reason-send",
                        W::Reject.text(l),
                        ButtonKind::Danger,
                    ),
                    (false, false),
                    (
                        send,
                        I::Reject {
                            row: row_ref,
                            reason,
                        },
                    ),
                )),
        )
}

fn settled(t: &Tokens, card: &RoutineProposal, size: SizeClass) -> Option<El> {
    let l = card.locale;
    let said = match &card.stage {
        ProposalStage::Accepted => W::Accepted.text(l).to_owned(),
        ProposalStage::Rejected {
            reason: Some(reason),
        } => W::RejectedWhy.say(l, &[("reason", reason.as_str())]),
        ProposalStage::Rejected { reason: None } => W::Rejected.text(l).to_owned(),
        ProposalStage::CloudUnavailable => W::CloudUnavailable.text(l).to_owned(),
        _ => return None,
    };
    Some(
        typography::meta(t, size, said.clone())
            .key("routine-proposal-settled")
            .role("status")
            .label(said)
            .live_region(LiveRegion::Polite),
    )
}

#[must_use]
pub fn routine_proposal_card<S: 'static>(
    t: &Tokens,
    card: &RoutineProposal,
    fields: &ProposalFields<'_, S>,
    size: SizeClass,
) -> El {
    let l = card.locale;
    let (title, note, _) = kind_words(card.kind);
    let head = col()
        .key(format!("routine-proposal-{}", card.id.as_str()))
        .role("group")
        .label(title.text(l))
        .busy(card.stage == ProposalStage::Sending)
        .w_full()
        .gap(t.layout.space.xs)
        .child(
            typography::item_title(t, size, title.text(l))
                .key("routine-proposal-title")
                .wrap(),
        )
        .child(
            typography::caption(t, size, note.text(l))
                .key("routine-proposal-note")
                .wrap(),
        )
        .child(
            typography::body_strong(t, size, card.name.clone())
                .key("routine-proposal-name-shown")
                .wrap(),
        )
        .children(body(t, card, (size, fields.send)));
    if let Some(record) = settled(t, card, size) {
        return head.child(record);
    }
    let tail = match &card.stage {
        ProposalStage::Editing => editing(t, card, fields),
        ProposalStage::Rejecting => rejecting(t, card, fields),
        ProposalStage::Failed { cause } => col()
            .w_full()
            .gap(t.layout.space.xs)
            .child(
                InlineNotice::new(
                    "routine-proposal-failed",
                    W::Failed.say(l, &[("cause", cause.as_str())]),
                )
                .size_class(size)
                .build(t)
                .live_region(LiveRegion::Assertive),
            )
            .child(actions(t, card, fields.send)),
        ProposalStage::CloudWaiting => col()
            .w_full()
            .gap(t.layout.space.xs)
            .child(
                InlineNotice::new("routine-proposal-cloud-waiting", W::CloudWaiting.text(l))
                    .size_class(size)
                    .build(t)
                    .live_region(LiveRegion::Polite),
            )
            .child(actions(t, card, fields.send)),
        _ => actions(t, card, fields.send),
    };
    head.child(tail)
}
