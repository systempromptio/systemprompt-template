//! The changes proposed to the open document: a header with how many wait,
//! then one card per proposal with who proposed it and when, their message,
//! the tracked lines in the diff colours the changes panel draws, and Accept
//! and Reject; where the server answers that this credential may not review,
//! the card offers "Review in the browser" and says why instead.

use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, row, text};
use systemprompt_ui_components::typography::TextRole;

use super::Dispatch;
use super::proposal_review::review;
use crate::frame::SizeClass;
use crate::frame::work::strings::{self as words, WorkWords};

pub use super::proposal_model::{ProposalCard, ProposalLine, ProposalLineKind, ProposalState};

fn line_height(t: &Tokens) -> f32 {
    (t.kit.ty.mono.size * 1.6).ceil()
}

// Why: the same sign, fill and ink as a line of the changes panel's diff,
// so an insert is told from a delete by more than colour.
fn line_row(
    t: &Tokens,
    index: usize,
    line: &ProposalLine,
    (size, locale): (SizeClass, Locale),
) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    let d = &t.diff;
    let (sign, fill, ink, label) = match line.kind {
        ProposalLineKind::Insert => (
            "+",
            Some(d.added_bg),
            d.added_fg,
            words::inserted(locale, &line.text),
        ),
        ProposalLineKind::Delete => (
            "-",
            Some(d.removed_bg),
            d.removed_fg,
            words::deleted(locale, &line.text),
        ),
        ProposalLineKind::Context => (
            " ",
            None,
            k.c.text_muted,
            words::unchanged(locale, &line.text),
        ),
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

fn card<S: 'static>(
    t: &Tokens,
    card: &ProposalCard,
    document: &str,
    (size, locale): (SizeClass, Locale),
    send: Dispatch<S>,
) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    let mut el = col()
        .key(format!("proposal-{}", card.id))
        .role("group")
        .label(words::change_from(locale, &card.author))
        .w_full()
        .px(s.sm)
        .pt(s.sm)
        .pb(s.sm)
        .gap(s.xs)
        .radius(k.radius.md)
        .border(t.layout.hairline, k.c.border_muted)
        .child(
            text(words::author(
                locale,
                &card.author,
                card.agent,
                &card.opened,
            ))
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
            .label(WorkWords::ChangedLines.text(locale))
            .w_full()
            .radius(k.radius.sm)
            .clip_soft(s.none)
            .children(
                card.lines
                    .iter()
                    .enumerate()
                    .map(|(i, line)| line_row(t, i, line, (size, locale))),
            ),
    );
    el.child(review(t, card, document, (size, locale), send))
}

// Why: The proposals waiting on `document`, by its id, in the order given.
#[must_use]
pub fn proposals<S: 'static>(
    t: &Tokens,
    document: &str,
    cards: &[ProposalCard],
    (size, locale): (SizeClass, Locale),
    send: Dispatch<S>,
) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    let n = cards.len();
    let head = row()
        .key("proposals-head")
        .w_full()
        .gap(s.sm)
        .center_y()
        .child(
            text(words::proposed_changes(locale, n))
                .key("proposals-count")
                .role("heading")
                .level(3)
                .font(TextRole::BodyStrong.style(t, size))
                .color(k.c.text_base)
                .grow(1.0)
                .truncate(),
        );
    col()
        .key("proposals")
        .role("group")
        .label(WorkWords::Proposals.text(locale))
        .w_full()
        .px(s.sm)
        .gap(s.sm)
        .child(head)
        .children(
            cards
                .iter()
                .map(|c| card(t, c, document, (size, locale), send)),
        )
}
