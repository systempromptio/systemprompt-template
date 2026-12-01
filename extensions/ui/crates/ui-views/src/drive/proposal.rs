//! The review of the changes proposed to the open document: a header with
//! how many wait and "Accept all", then one card per proposal with who
//! proposed it and when, their message, the tracked lines in the diff
//! colours the changes panel draws, and Accept and Reject. A proposal being
//! accepted or rejected shows it on its button and takes no second press; a
//! proposal in conflict with the document says why and offers a reload in
//! place of its buttons.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps, ButtonSize};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, row, text};
use systemprompt_ui_components::typography::TextRole;

use crate::frame::SizeClass;
use crate::frame::work::{WorkDispatch, WorkIntent, strings as words};

/// Where a proposal stands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProposalState {
    Open,
    Accepting,
    Rejecting,
    Conflict { reason: String },
    Failed { reason: String },
}

impl ProposalState {
    #[must_use]
    pub const fn busy(&self) -> bool {
        matches!(self, Self::Accepting | Self::Rejecting)
    }
}

/// How a tracked line reads against the document.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProposalLineKind {
    Context,
    Insert,
    Delete,
}

/// One tracked line of a proposal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProposalLine {
    pub kind: ProposalLineKind,
    pub text: String,
}

/// One proposed change, as plain data the host reads from the document's
/// store. `opened` is already in words ("2 minutes ago").
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProposalCard {
    pub id: String,
    pub author: String,
    pub agent: bool,
    pub message: Option<String>,
    pub opened: String,
    pub state: ProposalState,
    pub lines: Vec<ProposalLine>,
}

fn line_height(t: &Tokens) -> f32 {
    (t.kit.ty.mono.size * 1.6).ceil()
}

// Why: the same sign, fill and ink as a line of the changes panel's diff,
// so an insert is told from a delete by more than colour.
fn line_row(t: &Tokens, index: usize, line: &ProposalLine, size: SizeClass) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    let d = &t.diff;
    let (sign, fill, ink, label) = match line.kind {
        ProposalLineKind::Insert => ("+", Some(d.added_bg), d.added_fg, words::inserted(&line.text)),
        ProposalLineKind::Delete => ("-", Some(d.removed_bg), d.removed_fg, words::deleted(&line.text)),
        ProposalLineKind::Context => (" ", None, k.c.text_muted, words::unchanged(&line.text)),
    };
    let mut el = row()
        .key(format!("line-{index}"))
        .role("listitem")
        .label(label)
        .w_full()
        .min_h(line_height(t))
        .px(s.sm)
        .gap(s.xs)
        .items_start();
    if let Some(fill) = fill {
        el = el.fill(fill);
    }
    el.child(
        text(sign)
            .key("sign")
            .font(TextRole::Mono.style(t, size))
            .color(ink)
            .a11y_hidden(),
    )
    .child(
        text(line.text.clone())
            .key("code")
            .font(TextRole::Mono.style(t, size))
            .color(k.c.text_base)
            .grow(1.0)
            .shrink()
            .min_w(s.none)
            .wrap()
            .a11y_hidden(),
    )
}

fn note(t: &Tokens, key: String, line: String, size: SizeClass) -> El {
    text(line.clone())
        .key(key)
        .role("status")
        .label(line)
        .font(TextRole::Body.style(t, size))
        .color(t.kit.c.text_muted)
        .wrap()
        .w_full()
}

fn actions<S: 'static>(t: &Tokens, card: &ProposalCard, size: SizeClass, send: WorkDispatch<S>) -> El {
    let s = &t.layout.space;
    let busy = card.state.busy();
    let (accept_id, reject_id) = (card.id.clone(), card.id.clone());
    let accept = ButtonProps::new(format!("proposal-accept-{}", card.id), words::ACCEPT)
        .kind(ButtonKind::Primary)
        .size(ButtonSize::Small)
        .busy(card.state == ProposalState::Accepting)
        .disabled(busy)
        .view(t, move |state: &mut S| {
            send(state, WorkIntent::AcceptProposal(accept_id.clone()));
        })
        .label(words::accept_from(&card.author));
    let reject = ButtonProps::new(format!("proposal-reject-{}", card.id), words::REJECT)
        .kind(ButtonKind::Secondary)
        .size(ButtonSize::Small)
        .busy(card.state == ProposalState::Rejecting)
        .disabled(busy)
        .view(t, move |state: &mut S| {
            send(state, WorkIntent::RejectProposal(reject_id.clone()));
        })
        .label(words::reject_from(&card.author));
    let mut actions = col().key("proposal-actions").w_full().gap(s.xs);
    if let ProposalState::Failed { reason } = &card.state {
        actions = actions.child(note(
            t,
            format!("proposal-failed-{}", card.id),
            words::reason(words::FAILED, reason),
            size,
        ));
    }
    actions.child(row().key("proposal-buttons").gap(s.xs).center_y().child(accept).child(reject))
}

fn conflict<S: 'static>(
    t: &Tokens,
    card: &ProposalCard,
    reason: &str,
    document: &str,
    size: SizeClass,
    send: WorkDispatch<S>,
) -> El {
    let s = &t.layout.space;
    let document = document.to_owned();
    let reload = ButtonProps::new(format!("proposal-reload-{}", card.id), words::RELOAD)
        .kind(ButtonKind::Secondary)
        .size(ButtonSize::Small)
        .view(t, move |state: &mut S| {
            send(
                state,
                WorkIntent::ReloadProposals {
                    document: document.clone(),
                },
            );
        });
    col()
        .key("proposal-actions")
        .w_full()
        .gap(s.xs)
        .child(note(
            t,
            format!("proposal-conflict-{}", card.id),
            words::reason(words::CONFLICT, reason),
            size,
        ))
        .child(reload)
}

fn card<S: 'static>(
    t: &Tokens,
    card: &ProposalCard,
    document: &str,
    size: SizeClass,
    send: WorkDispatch<S>,
) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    let mut el = col()
        .key(format!("proposal-{}", card.id))
        .role("group")
        .label(words::change_from(&card.author))
        .w_full()
        .px(s.sm)
        .pt(s.sm)
        .pb(s.sm)
        .gap(s.xs)
        .radius(k.radius.md)
        .border(t.layout.hairline, k.c.border_muted)
        .child(
            text(words::author(&card.author, card.agent, &card.opened))
                .key("proposal-author")
                .font(TextRole::Meta.style(t, size))
                .color(k.c.text_muted)
                .truncate(),
        );
    if let Some(message) = &card.message {
        el = el.child(
            text(message.clone())
                .key("proposal-message")
                .font(TextRole::Body.style(t, size))
                .color(k.c.text_base)
                .wrap()
                .w_full(),
        );
    }
    el = el.child(
        col()
            .key("proposal-lines")
            .role("list")
            .label(words::CHANGED_LINES)
            .w_full()
            .radius(k.radius.sm)
            .clip_soft(s.none)
            .children(card.lines.iter().enumerate().map(|(i, line)| line_row(t, i, line, size))),
    );
    let footer = match &card.state {
        ProposalState::Conflict { reason } => conflict(t, card, reason, document, size, send),
        _ => actions(t, card, size, send),
    };
    el.child(footer)
}

// Why: The proposals waiting on `document`, by its id, in the order given.
#[must_use]
pub fn proposals<S: 'static>(
    t: &Tokens,
    document: &str,
    cards: &[ProposalCard],
    size: SizeClass,
    send: WorkDispatch<S>,
) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    let n = cards.len();
    let mut head = row()
        .key("proposals-head")
        .w_full()
        .gap(s.sm)
        .center_y()
        .child(
            text(words::proposed_changes(n))
                .key("proposals-count")
                .role("heading")
                .level(3)
                .font(TextRole::BodyStrong.style(t, size))
                .color(k.c.text_base)
                .grow(1.0)
                .truncate(),
        );
    if n >= 2 && !cards.iter().any(|c| c.state.busy()) {
        let document = document.to_owned();
        head = head.child(
            ButtonProps::new("proposal-accept-all", words::ACCEPT_ALL)
                .kind(ButtonKind::Secondary)
                .size(ButtonSize::Small)
                .view(t, move |state: &mut S| {
                    send(
                        state,
                        WorkIntent::AcceptAllProposals {
                            document: document.clone(),
                        },
                    );
                })
                .label(words::accept_all(n)),
        );
    }
    col()
        .key("proposals")
        .role("group")
        .label(words::PROPOSALS)
        .w_full()
        .px(s.sm)
        .gap(s.sm)
        .child(head)
        .children(cards.iter().map(|c| card(t, c, document, size, send)))
}
