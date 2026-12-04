//! The proposals to review as grouped Compact content: each one awaiting a
//! decision on its own card with Approve and Reject at touch height, then
//! those already decided on one card with how each ended. A reader the
//! proposals are refused to has nothing to review, so they see that, not a
//! failure to retry.

use systemprompt_ui_components::button::ButtonKind;
use systemprompt_ui_components::grouped::{self, GroupedCard, GroupedRow};
use systemprompt_ui_components::locale::Catalogue;
use systemprompt_ui_components::notice::InlineNotice;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, row};
use systemprompt_ui_components::typography;
use systemprompt_ui_sections::brain::{
    BrainIntent, BrainProblem, BrainState, ProposalRow, ProposalState, Ruling,
};

use super::look::{proposal_kind, proposal_state, toned, when};
use super::words::BrainCards as W;
use super::{At, Section, action};
use crate::compact::{empty_line, skeleton_card};

fn waiting<S: 'static>(
    t: &Tokens,
    state: &BrainState,
    proposal: &ProposalRow,
    (now, size, l): At,
    host: Section<S>,
) -> El {
    let sp = &t.layout.space;
    let id = &proposal.id;
    let age = when(l, proposal.at, now);
    let kind = proposal_kind(proposal.kind).text(l);
    let under = format!("{kind} · {} · {age}", proposal.analysis);
    let deciding = state.deciding_on(id);
    let busy = state.deciding.is_some();
    let approve = action(
        t,
        (
            &format!("proposal-{id}-approve"),
            W::Approve.text(l),
            ButtonKind::Primary,
        ),
        (deciding == Some(Ruling::Approve), busy, size),
        host,
        BrainIntent::Approve(id.clone()),
    );
    let reject = action(
        t,
        (
            &format!("proposal-{id}-reject"),
            W::Reject.text(l),
            ButtonKind::Secondary,
        ),
        (deciding == Some(Ruling::Reject), busy, size),
        host,
        BrainIntent::Reject(id.clone()),
    );
    col()
        .key(format!("proposal-{id}"))
        .role("group")
        .label(format!("{}, {under}", proposal.summary))
        .w_full()
        .padding(sp.md)
        .gap(sp.sm)
        .fill(t.phone.grouped_card)
        .radius(t.kit.radius.md)
        .child(
            typography::item_title(t, size, proposal.summary.clone())
                .wrap()
                .a11y_hidden(),
        )
        .child(typography::meta(t, size, under).wrap().a11y_hidden())
        .child(
            row()
                .key(format!("proposal-{id}-decide"))
                .w_full()
                .gap(sp.sm)
                .child(reject.grow(1.0))
                .child(approve.grow(1.0)),
        )
}

fn decided(t: &Tokens, proposal: &ProposalRow, (now, size, l): At) -> El {
    let (words, tone) = proposal_state(proposal.state);
    let words = words.text(l);
    let age = when(l, proposal.at, now);
    let id = &proposal.id;
    GroupedRow::new(format!("proposal-{id}"), proposal.summary.clone())
        .subtitle(age.clone())
        .trailing(toned(
            t,
            format!("proposal-{id}-state"),
            (words, tone),
            size,
        ))
        .label(format!("{words}: {}, {age}", proposal.summary))
        .build(t)
}

pub(super) fn proposals<S: 'static>(
    t: &Tokens,
    state: &BrainState,
    at: At,
    host: Section<S>,
) -> Vec<El> {
    let (_, size, l) = at;
    let mut out = Vec::new();
    if state.proposals_failed == Some(BrainProblem::Forbidden) {
        out.push(empty_line(
            t,
            "brain-no-proposals",
            W::NoProposals.text(l).to_owned(),
        ));
        return out;
    }
    if let Some(problem) = state.proposals_failed {
        let words = W::ProposalsUnread.say(l, &[("cause", &problem.text(l))]);
        out.push(
            InlineNotice::new("brain-proposals-unread", words)
                .size_class(size)
                .build(t),
        );
        out.push(action(
            t,
            (
                "brain-proposals-retry",
                W::Retry.text(l),
                ButtonKind::Secondary,
            ),
            (false, false, size),
            host,
            BrainIntent::Refresh,
        ));
    }
    let Some(rows) = &state.proposals else {
        if state.proposals_failed.is_none() {
            let loading = W::LoadingProposals.text(l);
            out.push(skeleton_card(t, "brain-proposals-loading", loading, None));
        }
        return out;
    };
    if rows.is_empty() {
        let words = format!("{} {}", W::NoProposals.text(l), W::NoProposalsNext.text(l));
        out.push(empty_line(t, "brain-no-proposals", words));
        return out;
    }
    out.extend(
        state
            .proposals_in(ProposalState::Open)
            .map(|proposal| waiting(t, state, proposal, at, host)),
    );
    let done: Vec<El> = rows
        .iter()
        .filter(|proposal| proposal.state != ProposalState::Open)
        .map(|proposal| decided(t, proposal, at))
        .collect();
    if !done.is_empty() {
        out.push(grouped::section_label(
            t,
            "brain-decided-title",
            W::Decided.text(l),
        ));
        out.push(
            GroupedCard::new("brain-decided", grouped::inset(t, None))
                .rows(done)
                .build(t),
        );
    }
    out
}
