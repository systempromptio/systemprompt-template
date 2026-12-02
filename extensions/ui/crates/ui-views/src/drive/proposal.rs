//! The changes proposed to the open document: a header with how many wait,
//! then one card per proposal with who proposed it and when, their message,
//! the tracked lines in the diff colours the changes panel draws, and one
//! action, "Review in the browser", with a line saying the edit is accepted
//! there, where the person is signed in as themselves.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps, ButtonSize};
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, row, text};
use systemprompt_ui_components::typography::TextRole;

use super::strings::DriveWords as W;
use super::{Dispatch, DriveIntent, strings};
use crate::frame::SizeClass;
use crate::frame::work::strings::{self as words, WorkWords};
use crate::transcript::RowRef;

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

fn note(t: &Tokens, key: String, line: &'static str, size: SizeClass) -> El {
    text(line)
        .key(key)
        .font(TextRole::Meta.style(t, size))
        .color(t.kit.c.text_muted)
        .wrap()
        .w_full()
}

// Why: only a person's own browser session may accept or reject an edit
// (the app's sign-in is classed as an agent), so the pane offers the one
// place it can be done and says why, never a button that cannot work.
fn review<S: 'static>(
    t: &Tokens,
    card: &ProposalCard,
    document: &str,
    (size, locale): (SizeClass, Locale),
    send: Dispatch<S>,
) -> El {
    let s = &t.layout.space;
    let document = document.to_owned();
    let key = format!("proposal-review-{}", card.id);
    let open = ButtonProps::new(key, W::ReviewInBrowser.text(locale))
        .kind(ButtonKind::Primary)
        .size(ButtonSize::Small)
        .view(t, move |state: &mut S| {
            send(
                state,
                DriveIntent::ReviewInBrowser(RowRef(document.clone())),
            );
        })
        .label(strings::review_from(locale, &card.author))
        .min_h(crate::look::hit(t, size));
    col()
        .key("proposal-actions")
        .w_full()
        .gap(s.xs)
        .child(open)
        .child(note(
            t,
            format!("proposal-where-{}", card.id),
            W::ReviewWhere.text(locale),
            size,
        ))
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
