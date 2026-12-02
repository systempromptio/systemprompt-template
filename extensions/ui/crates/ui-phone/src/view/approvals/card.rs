//! The request card: the call with its agent, its redacted input on the
//! code band, what an allow would grant and when it expires, then one
//! filled Allow, Allow for this session and a quiet Deny. A refusal is
//! drawn on the card, and a widening allow asks once more.

use systemprompt_identifiers::CallId;
use systemprompt_ui_components::avatar::Avatar;
use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::notice::{Callout, CalloutTone};
use systemprompt_ui_components::theme::rune::{El, LiveRegion, TextStyle, col, row, text};

use super::super::Ctx;
use super::super::states::{Empty, grouped_page, listed};
use crate::clock::absolute;
use crate::model::{ApprovalRow, DecidedRow, ListPhase};
use crate::route::Screen;
use crate::state::PhoneState;

fn actions(c: &Ctx<'_>, s: &PhoneState, item: &ApprovalRow) -> Vec<El> {
    let confirming = s.confirm_widening.as_ref() == Some(&item.id);
    let (allow_key, allow_words) = if confirming {
        ("confirm-allow", "Confirm allow")
    } else {
        ("allow", "Allow")
    };
    let allow_id = item.id.clone();
    let deny_id = item.id.clone();
    let session_id = item.id.clone();
    let mut out = Vec::new();
    if confirming && let Some(grant) = &item.widening {
        out.push(
            Callout::new(
                "widening",
                CalloutTone::Warning,
                "This widens the sandbox",
                grant.clone(),
            )
            .next_step("Press Confirm allow to grant it, or Back to keep it closed.")
            .size_class(c.size)
            .build(c.t),
        );
    }
    out.push(super::super::touch(
        ButtonProps::new(allow_key, allow_words)
            .size(super::super::control(c.size))
            .kind(ButtonKind::Primary)
            .busy(item.deciding)
            .disabled(item.deciding)
            .view(c.t, move |s: &mut PhoneState| {
                s.decide(allow_id.clone(), true);
            }),
        c,
    ));
    if item.widening.is_none() {
        out.push(super::super::touch(
            ButtonProps::new("allow-session", "Allow for this session")
                .size(super::super::control(c.size))
                .disabled(item.deciding)
                .view(c.t, move |s: &mut PhoneState| {
                    s.allow_for_session(session_id.clone());
                }),
            c,
        ));
    }
    out.push(super::super::touch(
        ButtonProps::new("deny", "Deny")
            .size(super::super::control(c.size))
            .kind(ButtonKind::Secondary)
            .disabled(item.deciding)
            .view(c.t, move |s: &mut PhoneState| {
                s.decide(deny_id.clone(), false);
            }),
        c,
    ));
    out
}

fn sheet(c: &Ctx<'_>, key: &str) -> El {
    let sp = &c.t.layout.space;
    col()
        .key(key.to_owned())
        .w_full()
        .padding(sp.md)
        .gap(sp.sm)
        .fill(c.t.phone.grouped_card)
        .radius(c.t.kit.radius.md)
}

fn title(c: &Ctx<'_>, words: &str) -> El {
    let t = c.t;
    text(words.to_owned())
        .key("request-tool")
        .font(TextStyle {
            weight: t.headings.title.weight,
            ..t.kit.ty.body
        })
        .color(t.phone.text_strong)
}

fn facts(c: &Ctx<'_>, item: &ApprovalRow) -> El {
    let t = c.t;
    let p = &t.phone;
    let sp = &t.layout.space;
    let mut card = sheet(c, "request")
        .child(
            row()
                .key("request-head")
                .w_full()
                .gap(sp.sm)
                .center_y()
                .child(Avatar::new(item.agent.clone(), item.agent.clone()).build(t))
                .child(
                    col().grow(1.0).shrink().child(title(c, &item.tool)).child(
                        text(format!("From {}", item.agent))
                            .key("request-agent")
                            .font(t.kit.ty.text_small)
                            .color(p.text_tertiary),
                    ),
                ),
        )
        .child(
            col()
                .key("request-summary-band")
                .w_full()
                .padding(sp.sm)
                .radius(t.layout.control_radius)
                .fill(p.code_band)
                .child(
                    text(item.summary.clone())
                        .key("request-summary")
                        .font(t.kit.ty.mono)
                        .color(p.text)
                        .wrap(),
                ),
        );
    if let Some(grant) = &item.widening {
        card = card.child(
            text(grant.clone())
                .key("request-grant")
                .font(t.kit.ty.ui)
                .color(p.text)
                .wrap(),
        );
    }
    if let Some(rule) = &item.rule {
        let held = format!("Held by {rule}");
        card = card.child(
            text(held.clone())
                .key("request-rule")
                .label(held)
                .font(t.kit.ty.text_small)
                .color(p.text_secondary)
                .wrap(),
        );
    }
    let times = format!(
        "Requested {}. Expires {}.",
        absolute(item.requested_at),
        absolute(item.expires_at)
    );
    card.child(
        text(times.clone())
            .key("request-times")
            .label(times)
            .font(t.kit.ty.text_small)
            .color(p.text_tertiary)
            .wrap(),
    )
}

fn resolved(c: &Ctx<'_>, item: &DecidedRow) -> El {
    let who = item
        .by
        .as_ref()
        .map_or_else(String::new, |by| format!(" by {by}"));
    let elsewhere = if item.elsewhere {
        " on another device"
    } else {
        ""
    };
    let words = format!("{}{who}{elsewhere}, {}.", item.outcome, absolute(item.at));
    sheet(c, "request").child(title(c, &item.tool)).child(
        text(words.clone())
            .key("resolved")
            .role("status")
            .label(words)
            .font(c.t.kit.ty.ui)
            .color(c.t.phone.text)
            .wrap()
            .live_region(LiveRegion::Polite),
    )
}

pub(crate) fn card(c: &Ctx<'_>, s: &PhoneState, id: &CallId) -> El {
    let model = &s.approvals;
    let mut children = Vec::new();
    if let Some(item) = model.pending_row(id) {
        children.push(facts(c, item));
        if let Some(why) = model.fault_for(id) {
            children.push(
                Callout::new(
                    "refused",
                    CalloutTone::Danger,
                    "The decision did not go through",
                    why,
                )
                .next_step("The request is still waiting. Try again.")
                .size_class(c.size)
                .build(c.t)
                .live_region(LiveRegion::Assertive),
            );
        }
        children.extend(actions(c, s, item));
    } else if let Some(item) = model.decided_row(id) {
        children.push(resolved(c, item));
    } else {
        children.extend(listed(
            c,
            &ListPhase::Loading,
            Vec::new(),
            &Empty {
                what: "the request",
                title: "",
                next: "",
                leading: None,
            },
            &Screen::Approvals,
        ));
    }
    grouped_page(c, s, "approval-card", "Request", children)
}
