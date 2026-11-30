//! The approval queue and the request card. The tapped row becomes the card
//! (one matched id on both). The card shows the call, its redacted input,
//! what an allow would grant and when it expires, with one filled Allow and
//! a danger Deny. A press shows in flight with the other action disabled; the
//! card reads resolved only when the instance has recorded it, and a refusal
//! returns it to pending with the reason. An allow that widens the sandbox
//! asks once more, naming what it grants.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::chip::{Chip, ChipTone};
use systemprompt_ui_components::list_row::ListRow;
use systemprompt_ui_components::notice::{Callout, CalloutTone};
use systemprompt_ui_components::theme::rune::{El, LiveRegion, col, row};
use systemprompt_ui_components::typography::{body, item_title, meta, mono, section_title};

use super::Ctx;
use super::states::{Empty, listed, page};
use crate::clock::{absolute, relative};
use crate::model::{ApprovalRow, DecidedRow, Tone};
use crate::route::Screen;
use crate::state::PhoneState;

/// The id a row and its card share for the matched flight.
#[must_use]
pub fn matched(id: &str) -> String {
    format!("approval/{id}")
}

pub(super) const fn badge_tone(tone: Tone) -> ChipTone {
    match tone {
        Tone::Neutral => ChipTone::Neutral,
        Tone::Active => ChipTone::Info,
        Tone::Waiting => ChipTone::Warning,
        Tone::Good => ChipTone::Success,
        Tone::Bad => ChipTone::Danger,
    }
}

fn pending_row(c: &Ctx<'_>, item: &ApprovalRow) -> El {
    let id = item.id.clone();
    let words = format!(
        "{}, from {}, {}, requested {}, expires {}",
        item.tool,
        item.agent,
        item.summary,
        absolute(item.requested_at),
        absolute(item.expires_at)
    );
    ListRow::new(format!("approval-{}", item.id), item.tool.clone())
        .subtitle(format!("{} · {}", item.agent, item.summary))
        .meta(relative(c.now, item.requested_at))
        .tall()
        .on_press(move |s: &mut PhoneState| s.open_approval(id.clone()))
        .build(c.t)
        .role("button")
        .min_h(c.size.hit_target(c.t))
        .label(words)
        .matched(matched(&item.id))
}

fn decided_line(c: &Ctx<'_>, item: &DecidedRow) -> El {
    let who = match (&item.by, item.elsewhere) {
        (Some(by), _) => format!(" by {by}"),
        (None, true) => " on another device".to_owned(),
        (None, false) => String::new(),
    };
    let words = format!(
        "{}: {}{who}, {}",
        item.tool,
        item.outcome,
        absolute(item.at)
    );
    row()
        .key(format!("decided-{}", item.id))
        .w_full()
        .gap(c.t.layout.space.sm)
        .center_y()
        .label(words)
        .child(
            item_title(c.t, c.size, item.tool.clone())
                .truncate()
                .shrink()
                .a11y_hidden(),
        )
        .child(
            Chip::new("outcome", item.outcome.clone())
                .tone(badge_tone(item.tone))
                .build(c.t),
        )
        .child(meta(c.t, c.size, relative(c.now, item.at)).a11y_hidden())
}

/// The queue: pending calls first, then what was decided.
pub fn queue(c: &Ctx<'_>, s: &PhoneState) -> El {
    let model = &s.approvals;
    let rows = model
        .pending
        .iter()
        .map(|item| pending_row(c, item))
        .collect();
    let empty = Empty {
        what: "approvals",
        title: "Nothing is waiting for you",
        next: "Held calls from your sessions appear here as they arrive.",
    };
    let mut children = vec![
        col()
            .key("pending")
            .w_full()
            .live_region(LiveRegion::Polite)
            .label(format!("{} waiting", model.pending.len()))
            .children(listed(c, &model.phase, rows, &empty, &Screen::Approvals)),
    ];
    if !model.decided.is_empty() {
        children.push(section_title(c.t, c.size, "Decided").key("decided-heading"));
        children.extend(model.decided.iter().map(|item| decided_line(c, item)));
    }
    page(c, "approvals-list", "Approvals", children)
}

fn actions(c: &Ctx<'_>, s: &PhoneState, item: &ApprovalRow) -> Vec<El> {
    let confirming = s.confirm_widening.as_deref() == Some(item.id.as_str());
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
    out.push(super::touch(
        ButtonProps::new(allow_key, allow_words)
            .size(super::control(c.size))
            .kind(ButtonKind::Primary)
            .busy(item.deciding)
            .disabled(item.deciding)
            .view(c.t, move |s: &mut PhoneState| {
                s.decide(allow_id.clone(), true)
            }),
        c,
    ));
    if item.widening.is_none() {
        out.push(super::touch(
            ButtonProps::new("allow-session", "Allow for this session")
                .size(super::control(c.size))
                .disabled(item.deciding)
                .view(c.t, move |s: &mut PhoneState| {
                    s.allow_for_session(session_id.clone())
                }),
            c,
        ));
    }
    out.push(super::touch(
        ButtonProps::new("deny", "Deny")
            .size(super::control(c.size))
            .kind(ButtonKind::Danger)
            .disabled(item.deciding)
            .view(c.t, move |s: &mut PhoneState| {
                s.decide(deny_id.clone(), false)
            }),
        c,
    ));
    out
}

/// The request card for `id`: pending with its actions, or resolved.
pub fn card(c: &Ctx<'_>, s: &PhoneState, id: &str) -> El {
    let sp = &c.t.layout.space;
    let model = &s.approvals;
    let mut children = Vec::new();
    if let Some(item) = model.pending_row(id) {
        let mut facts = col()
            .key("request")
            .w_full()
            .gap(sp.sm)
            .matched(matched(id))
            .child(item_title(c.t, c.size, item.tool.clone()).key("request-tool"))
            .child(meta(c.t, c.size, format!("From {}", item.agent)).key("request-agent"))
            .child(
                mono(c.t, c.size, item.summary.clone())
                    .key("request-summary")
                    .wrap(),
            );
        if let Some(grant) = &item.widening {
            facts = facts.child(body(c.t, c.size, grant.clone()).key("request-grant").wrap());
        }
        let times = format!(
            "Requested {}. Expires {}.",
            absolute(item.requested_at),
            absolute(item.expires_at)
        );
        facts = facts.child(
            meta(c.t, c.size, times.clone())
                .key("request-times")
                .label(times),
        );
        children.push(facts);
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
        children.push(item_title(c.t, c.size, item.tool.clone()).key("request-tool"));
        children.push(
            body(c.t, c.size, words.clone())
                .key("resolved")
                .role("status")
                .label(words)
                .live_region(LiveRegion::Polite),
        );
    } else {
        children.extend(listed(
            c,
            &crate::model::ListPhase::Loading,
            Vec::new(),
            &Empty {
                what: "the request",
                title: "",
                next: "",
            },
            &Screen::Approvals,
        ));
    }
    page(c, "approval-card", "Request", children)
}
