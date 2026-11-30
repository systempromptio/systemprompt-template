//! The approval dock: the rule that asks, the transcript's own approval card
//! (what will happen, the exact subject in mono, Deny and Approve), the keys
//! that answer it, and "always allow" as a second step that names its scope
//! before it widens anything.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::motion;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, LiveRegion, col, row, text};

use super::{DockHost, DockIntent, strings};
use crate::pickers::key_hints;
use crate::transcript::{PendingApproval, RowRef, approval_card};

// Why: the card under it already names the request; the dock's own line
// says which rule asks for it.
fn header(t: &Tokens, approval: &PendingApproval) -> El {
    let k = &t.kit;
    text(strings::rule(approval.request.permission.trim()))
        .key("dock-approval-rule")
        .font(k.ty.small_medium)
        .color(k.c.text_muted)
        .wrap()
        .w_full()
}

fn widen_button<S: 'static>(
    t: &Tokens,
    approval: &PendingApproval,
    size: SizeClass,
    host: DockHost<S>,
) -> El {
    let call = RowRef(approval.call.clone());
    let send = host.send;
    let el = ButtonProps::new(format!("widen-{}", approval.call), strings::ALWAYS_ASK)
        .kind(ButtonKind::Ghost)
        .disabled(approval.phase.in_flight() || approval.request.always.is_empty())
        .view(t, move |state: &mut S| {
            send(state, DockIntent::Widen(call.clone()))
        })
        .min_h(crate::frame::hit_target(t, size));
    if size.is_compact() { el.grow(1.0) } else { el }
}

// Why: the second step of widening: the exact patterns that would stop
// asking, then Keep asking and the confirming button.
fn widen_confirm<S: 'static>(
    t: &Tokens,
    approval: &PendingApproval,
    size: SizeClass,
    host: DockHost<S>,
) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    let send = host.send;
    let hit = crate::frame::hit_target(t, size);
    let (keep, yes) = (RowRef(approval.call.clone()), RowRef(approval.call.clone()));
    let grow = |el: El| if size.is_compact() { el.grow(1.0) } else { el };
    let buttons = row()
        .key("dock-widen-actions")
        .w_full()
        .gap(s.sm)
        .justify_end()
        .child(grow(
            ButtonProps::new(
                format!("keep-asking-{}", approval.call),
                strings::KEEP_ASKING,
            )
            .kind(ButtonKind::Secondary)
            .view(t, move |state: &mut S| {
                send(state, DockIntent::CancelWiden(keep.clone()))
            })
            .min_h(hit),
        ))
        .child(grow(
            ButtonProps::new(format!("always-{}", approval.call), strings::ALWAYS_CONFIRM)
                .kind(ButtonKind::Primary)
                .view(t, move |state: &mut S| {
                    send(state, DockIntent::ConfirmWiden(yes.clone()))
                })
                .min_h(hit),
        ));
    motion::reflow(
        t,
        col()
            .key("dock-widen")
            .role("group")
            .label(strings::ALWAYS_ASK)
            .w_full()
            .gap(s.xs)
            .padding(s.sm)
            .radius(k.radius.md)
            .fill(k.c.layer_02)
            .live_region(LiveRegion::Polite)
            .child(
                text(strings::widen_scope(&approval.request.always))
                    .key("dock-widen-scope")
                    .font(k.ty.small)
                    .color(k.c.text_base)
                    .wrap()
                    .w_full(),
            )
            .child(buttons),
    )
}

pub fn approval_dock<S: 'static>(
    t: &Tokens,
    approval: &PendingApproval,
    widening: bool,
    size: SizeClass,
    host: DockHost<S>,
) -> El {
    let s = &t.layout.space;
    let mut body = col()
        .key(format!("dock-approval-{}", approval.call))
        .w_full()
        .gap(s.sm)
        .child(header(t, approval))
        .child(approval_card(t, approval, size, host.card));
    body = if widening {
        body.child(widen_confirm(t, approval, size, host))
    } else {
        let hints: &[(&str, &str)] = &[
            ("Enter", strings::APPROVE),
            ("Esc", strings::DENY),
            ("A", strings::ALWAYS_ASK),
        ];
        let mut foot = row()
            .key("dock-approval-foot")
            .w_full()
            .gap(s.sm)
            .center_y()
            .child(widen_button(t, approval, size, host));
        if !size.is_compact() {
            foot = foot.child(row().grow(1.0)).child(key_hints(t, hints));
        }
        body.child(foot)
    };
    body
}
