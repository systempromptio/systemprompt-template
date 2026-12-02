//! The approval queue and the request card on the grouped ground. Pending
//! calls are avatar rows on one card, decided ones a second card with
//! their outcome as a small mark. The card shows the call, its redacted
//! input, what an allow would grant and when it expires, with one filled
//! Allow and a quiet Deny. A press shows in flight with the other action
//! disabled; the card reads resolved only when the instance has recorded
//! it, and a refusal returns it to pending with the reason. An allow that
//! widens the sandbox asks once more, naming what it grants.

use systemprompt_ui_components::avatar::Avatar;
use systemprompt_ui_components::feedback::Tone as Status;
use systemprompt_ui_components::grouped::{self, GroupedCard, GroupedRow};
use systemprompt_ui_components::theme::rune::{El, LiveRegion, col};

mod card;

pub(super) use card::card;

use super::Ctx;
use super::states::{Empty, carded, grouped_page};
use crate::clock::{absolute, relative};
use crate::model::{ApprovalRow, DecidedRow, Tone};
use crate::route::Screen;
use crate::state::PhoneState;

pub(super) fn tone_mark(c: &Ctx<'_>, key: &str, tone: Tone, words: &str) -> Option<El> {
    let t = c.t;
    let color = match tone {
        Tone::Neutral => return None,
        Tone::Active => t.phone.signal,
        Tone::Waiting => Status::Warning.colors(t).solid,
        Tone::Good => Status::Success.colors(t).solid,
        Tone::Bad => Status::Danger.colors(t).solid,
    };
    Some(grouped::mark(
        t,
        key.to_owned(),
        words.to_owned(),
        color,
        false,
    ))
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
    GroupedRow::new(format!("approval-{}", item.id), item.tool.clone())
        .subtitle(format!("{} · {}", item.agent, item.summary))
        .leading(Avatar::new(item.agent.clone(), item.agent.clone()).build(c.t))
        .meta(relative(c.now, item.requested_at))
        .chevron()
        .label(words)
        .on_press(move |s: &mut PhoneState| s.open_approval(id.clone()))
        .build(c.t)
}

fn decided_row(c: &Ctx<'_>, item: &DecidedRow) -> El {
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
    let mut entry = GroupedRow::new(format!("decided-{}", item.id), item.tool.clone())
        .subtitle(format!("{}{who}", item.outcome))
        .meta(relative(c.now, item.at))
        .label(words);
    if let Some(mark) = tone_mark(c, "outcome", item.tone, &item.outcome) {
        entry = entry.trailing(mark);
    }
    entry.build(c.t)
}

pub(super) fn queue(c: &Ctx<'_>, s: &PhoneState) -> El {
    let model = &s.approvals;
    let rows = model
        .pending
        .iter()
        .map(|item| pending_row(c, item))
        .collect();
    let empty = Empty {
        what: "approvals",
        title: "Nothing is waiting for you.",
        next: "Held calls from your sessions appear here as they arrive.",
        leading: Some(Avatar::default_side(c.t)),
    };
    let mut children = vec![
        col()
            .key("pending")
            .w_full()
            .live_region(LiveRegion::Polite)
            .label(format!("{} waiting", model.pending.len()))
            .children(carded(c, &model.phase, rows, &empty, &Screen::Approvals)),
    ];
    if !model.decided.is_empty() {
        children.push(grouped::section_label(c.t, "decided-heading", "Decided"));
        children.push(
            GroupedCard::new("decided", grouped::inset(c.t, None))
                .rows(model.decided.iter().map(|item| decided_row(c, item)))
                .build(c.t),
        );
    }
    grouped_page(c, s, "approvals-list", "Approvals", children)
}
