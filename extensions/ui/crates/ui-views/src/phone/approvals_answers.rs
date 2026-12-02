//! A request's page on the phone: the request's facts as the transcript
//! draws them, then its answers (Always allow when the request can widen,
//! Deny in the danger tone with an optional reason, Approve filled), each a
//! full-width row; the confirm step that names the exact root before an
//! allow for the session; and, once settled, the outcome where the answers
//! stood. An answer is drawn in flight until the queue reports it.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::surface::{Elevation, Notch, Surface};
use systemprompt_ui_components::text_field::TextFieldProps;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, LiveRegion, TextEdit, col, text};
use systemprompt_ui_components::typography::TextRole;

use super::PhoneShell;
use super::approvals::{ApprovalsSlot, CardIntent, REASON, answer, reason};
use super::danger::{self, DangerAction};
use crate::frame::SizeClass;
use crate::governance::{PageLoad, stale_line};
use crate::look;
use crate::transcript::{
    ApprovalPhase, ApprovalRecord, PendingApproval, approval_facts_body, approval_record_body,
};

const CARD: &str = "Approval request";
const APPROVE: &str = "Approve";
const APPROVING: &str = "Approving";
const DENY: &str = "Deny";
const DENYING: &str = "Denying";
const ALWAYS: &str = "Always allow…";
const CONFIRM: &str = "Always allow";
const CANCEL: &str = "Cancel";
const FEEDBACK: &str = "Reason for denying";
const FEEDBACK_HINT: &str = "Optional. The agent is told why.";

fn surface(t: &Tokens, call: &str, held: Option<&ApprovalsSlot>, size: SizeClass) -> Surface {
    let mut card = Surface::new(format!("approval-card-{call}"))
        .elevation(Elevation::Raised)
        .notch(Notch::Small)
        .label(CARD);
    if let Some(PageLoad::Stale { since, cause }) = held.map(|slot| &slot.list.load) {
        card = card.child(stale_line(t, "approval-stale", *since, cause, size));
    }
    card
}

fn press(intent: CardIntent) -> impl Fn(&mut PhoneShell) + 'static {
    move |shell: &mut PhoneShell| answer(shell, intent.clone())
}

// Why: Deny reads the reason as it stands at the press, trimmed, none when
// blank.
fn deny(call: String) -> impl Fn(&mut PhoneShell) + 'static {
    move |shell: &mut PhoneShell| {
        let words = reason(shell).text.trim().to_owned();
        let feedback = (!words.is_empty()).then_some(words);
        answer(
            shell,
            CardIntent::Deny {
                call: call.clone(),
                feedback,
            },
        );
    }
}

fn answers(t: &Tokens, approval: &PendingApproval, size: SizeClass) -> El {
    let call = approval.call.as_str();
    let phase = &approval.phase;
    let busy = phase.in_flight();
    let height = look::control_height(t, size);
    let deny = danger::danger_action(
        t,
        DangerAction {
            key: format!("deny-{call}"),
            label: if matches!(phase, ApprovalPhase::Denying { .. }) {
                DENYING
            } else {
                DENY
            },
            name: format!("{DENY}: {}", approval.request.title.trim()),
            busy: false,
            disabled: busy,
            height,
        },
        deny(call.to_owned()),
    );
    let approve = ButtonProps::new(
        format!("approve-{call}"),
        if matches!(phase, ApprovalPhase::Approving) {
            APPROVING
        } else {
            APPROVE
        },
    )
    .kind(ButtonKind::Primary)
    .disabled(busy)
    .view(t, press(CardIntent::Approve(call.to_owned())))
    .min_h(height);
    let always = approval.root().map(|_| {
        ButtonProps::new(format!("approval-always-{call}"), ALWAYS)
            .kind(ButtonKind::Secondary)
            .disabled(busy)
            .view(t, press(CardIntent::Widen(call.to_owned())))
            .min_h(look::hit(t, size))
            .w_full()
    });
    col()
        .key("approval-foot")
        .w_full()
        .gap(t.layout.space.xs)
        .children(always)
        .child(deny.w_full())
        .child(approve.w_full())
}

fn widen(t: &Tokens, approval: &PendingApproval, size: SizeClass) -> El {
    let call = approval.call.as_str();
    let busy = matches!(approval.phase, ApprovalPhase::ApprovingAlways);
    let height = look::control_height(t, size);
    let cancel = ButtonProps::new(format!("cancel-always-{call}"), CANCEL)
        .kind(ButtonKind::Secondary)
        .disabled(busy)
        .view(t, press(CardIntent::CancelWiden))
        .min_h(height)
        .w_full();
    let confirm = ButtonProps::new(format!("approve-always-{call}"), CONFIRM)
        .kind(ButtonKind::Primary)
        .disabled(busy)
        .view(t, press(CardIntent::ConfirmWiden(call.to_owned())))
        .min_h(height)
        .w_full();
    col()
        .key("always-confirm")
        .role("group")
        .label(CONFIRM)
        .w_full()
        .gap(t.layout.space.xs)
        .child(
            text(approval.root().unwrap_or_default())
                .key("always-root")
                .font(TextRole::Mono.style(t, size))
                .color(t.kit.c.text_base)
                .wrap()
                .w_full(),
        )
        .child(cancel)
        .child(confirm)
}

// Why: the reason can be typed while the request is asking or was refused,
// and stays readable, disabled, while the denial is in flight.
fn feedback(t: &Tokens, shell: &PhoneShell, phase: &ApprovalPhase) -> Option<El> {
    let open = matches!(
        phase,
        ApprovalPhase::Asking | ApprovalPhase::Refused { .. } | ApprovalPhase::Denying { .. }
    );
    let empty = TextEdit::default();
    let draft = shell.drafts.get(REASON).unwrap_or(&empty);
    open.then(|| {
        TextFieldProps::new("deny-feedback", FEEDBACK)
            .hint(FEEDBACK_HINT)
            .disabled(matches!(phase, ApprovalPhase::Denying { .. }))
            .view(t, draft, reason)
    })
}

pub(super) fn request_card(
    t: &Tokens,
    shell: &PhoneShell,
    held: Option<&ApprovalsSlot>,
    approval: &PendingApproval,
    size: SizeClass,
) -> El {
    let foot = match approval.phase {
        ApprovalPhase::Widening | ApprovalPhase::ApprovingAlways => widen(t, approval, size),
        _ => answers(t, approval, size),
    };
    let body = col()
        .key("approval-content")
        .w_full()
        .gap(t.layout.space.sm)
        .child(approval_facts_body(t, approval, size))
        .children(feedback(t, shell, &approval.phase))
        .child(foot);
    surface(t, &approval.call, held, size)
        .child(body)
        .build(t)
        .w_full()
        .busy(approval.phase.in_flight())
        .live_region(LiveRegion::Polite)
}

pub(super) fn settled_card(
    t: &Tokens,
    held: Option<&ApprovalsSlot>,
    record: &ApprovalRecord,
    size: SizeClass,
) -> El {
    surface(t, &record.call, held, size)
        .child(approval_record_body(t, record, size))
        .build(t)
        .w_full()
        .live_region(LiveRegion::Polite)
}
