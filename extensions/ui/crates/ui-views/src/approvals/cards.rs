//! The approvals queue as grouped Compact content, for a host whose chrome
//! owns the title and the scroll: the requests waiting on one card, most
//! urgent first, then the recent decisions on a second, each with how it
//! ended as a small mark.

use systemprompt_ui_components::avatar::Avatar;
use systemprompt_ui_components::feedback::Tone;
use systemprompt_ui_components::glyphs;
use systemprompt_ui_components::grouped::{self, GroupedCard, GroupedRow};
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::notice::{Callout, CalloutTone, InlineNotice};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, LiveRegion, col};

use super::strings::{self, ApprovalWords as W, word};
use super::{
    ApprovalsIntent, ApprovalsModel, Decision, Dispatch, QueueLoad, RecentApproval, RecentOutcome,
    WaitingApproval,
};
use crate::compact::{Nothing, skeleton_card};
use crate::governance::ago_in;
use crate::notifications::age;

pub const QUEUE_CARDS_KEY: &str = "approvals-cards";

fn call<S: 'static>(send: Dispatch<S>, intent: ApprovalsIntent) -> impl Fn(&mut S) + 'static {
    move |state: &mut S| send(state, intent.clone())
}

fn waiting_row<S: 'static>(
    t: &Tokens,
    request: &WaitingApproval,
    sending: bool,
    l: Locale,
    send: Dispatch<S>,
) -> El {
    let subject = format!("{} · {}", request.agent, request.summary);
    let meta = if sending {
        word(l, W::Sending).to_owned()
    } else {
        strings::lapses(l, request.lapses_in_ms)
    };
    let said = W::RowSaid.say(
        l,
        &[
            (
                "title",
                &strings::waiting_label(l, &request.tool, &request.agent),
            ),
            ("subject", &request.summary),
            ("meta", &meta),
        ],
    );
    GroupedRow::new(format!("approval-{}", request.call), request.tool.clone())
        .subtitle(subject)
        .leading(Avatar::new(request.agent.clone(), request.agent.clone()).build(t))
        .meta(meta)
        .chevron()
        .label(said)
        .on_press(call(send, ApprovalsIntent::Open(request.call.clone())))
        .build(t)
}

// Why: how a request ended at a glance; one that lapsed carries no mark.
fn outcome_mark(t: &Tokens, outcome: RecentOutcome, words: &str) -> Option<El> {
    let tone = match outcome {
        RecentOutcome::Decided(Decision::Denied)
        | RecentOutcome::DecidedElsewhere(Decision::Denied) => Tone::Danger,
        RecentOutcome::Decided(_) | RecentOutcome::DecidedElsewhere(_) => Tone::Success,
        RecentOutcome::TimedOut | RecentOutcome::Expired => return None,
    };
    Some(grouped::mark(
        t,
        "outcome",
        words.to_owned(),
        tone.colors(t).solid,
        false,
    ))
}

fn recent_row<S: 'static>(
    t: &Tokens,
    decided: &RecentApproval,
    l: Locale,
    send: Dispatch<S>,
) -> El {
    let outcome = strings::ended(l, decided);
    let when = ago_in(l, age(decided.ago));
    let said = W::RowSaid.say(
        l,
        &[
            ("title", &decided.tool),
            ("subject", &outcome),
            ("meta", &when),
        ],
    );
    let mut entry = GroupedRow::new(format!("decided-{}", decided.call), decided.tool.clone())
        .subtitle(outcome.clone())
        .meta(when)
        .label(said)
        .on_press(call(send, ApprovalsIntent::Open(decided.call.clone())));
    if let Some(mark) = outcome_mark(t, decided.outcome, &outcome) {
        entry = entry.trailing(mark);
    }
    entry.build(t)
}

fn lists<S: 'static>(t: &Tokens, model: &ApprovalsModel, send: Dispatch<S>) -> Vec<El> {
    let l = model.locale;
    let mut out = Vec::new();
    if model.waiting.is_empty() {
        out.push(
            Nothing {
                key: "approvals-empty",
                glyph: &glyphs::SHIELD_CHECK,
                title: word(l, W::EmptyTitle),
                next: word(l, W::EmptyNext),
            }
            .build(t),
        );
    } else {
        let mut waiting: Vec<&WaitingApproval> = model.waiting.iter().collect();
        waiting.sort_by_key(|request| request.lapses_in_ms);
        let side = Avatar::default_side(t);
        out.push(grouped::section_label(
            t,
            "approvals-waiting-title",
            word(l, W::Waiting),
        ));
        out.push(
            GroupedCard::new("approvals-waiting", grouped::inset(t, Some(side)))
                .rows(waiting.into_iter().map(|request| {
                    let sending = model.sending.contains(&request.call);
                    waiting_row(t, request, sending, l, send)
                }))
                .build(t),
        );
    }
    if !model.recent.is_empty() {
        out.push(grouped::section_label(
            t,
            "approvals-recent-title",
            word(l, W::Recent),
        ));
        out.push(
            GroupedCard::new("approvals-recent", grouped::inset(t, None))
                .rows(
                    model
                        .recent
                        .iter()
                        .map(|decided| recent_row(t, decided, l, send)),
                )
                .build(t),
        );
    }
    out
}

fn by_load<S: 'static>(
    t: &Tokens,
    model: &ApprovalsModel,
    size: SizeClass,
    send: Dispatch<S>,
) -> Vec<El> {
    let l = model.locale;
    let say = |key: W| word(l, key).to_owned();
    match &model.load {
        QueueLoad::Loading => vec![skeleton_card(
            t,
            "approvals-loading",
            word(l, W::Loading),
            Some(Avatar::default_side(t)),
        )],
        QueueLoad::Failed { cause } => vec![
            Callout::new(
                "approvals-failed",
                CalloutTone::Danger,
                say(W::Unavailable),
                cause.clone(),
            )
            .size_class(size)
            .action(say(W::Retry), call(send, ApprovalsIntent::Refresh))
            .build(t),
        ],
        QueueLoad::Refused { reason } => vec![
            Callout::new(
                "approvals-refused",
                CalloutTone::Info,
                say(W::NotHere),
                reason.clone(),
            )
            .size_class(size)
            .build(t),
        ],
        QueueLoad::Stale { since, cause } => {
            let when = ago_in(l, age(*since));
            let words = W::StaleSince.say(l, &[("when", &when), ("cause", cause)]);
            let mut out = vec![
                InlineNotice::new("approvals-stale", words)
                    .size_class(size)
                    .action(say(W::Refresh), call(send, ApprovalsIntent::Refresh))
                    .build(t),
            ];
            out.extend(lists(t, model, send));
            out
        },
        QueueLoad::Ready => lists(t, model, send),
    }
}

pub fn queue_cards<S: 'static>(
    t: &Tokens,
    model: &ApprovalsModel,
    size: SizeClass,
    send: Dispatch<S>,
) -> Vec<El> {
    let count = model.waiting.len().to_string();
    vec![
        col()
            .key(QUEUE_CARDS_KEY)
            .role("region")
            .label(W::WaitingCount.say(model.locale, &[("count", &count)]))
            .live_region(LiveRegion::Polite)
            .w_full()
            .gap(t.layout.space.sm)
            .children(by_load(t, model, size, send)),
    ]
}
