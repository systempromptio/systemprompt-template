//! The Review tab: disputes, facts due for review and proposals.

use systemprompt_screens::brain::Load;
use systemprompt_ui_components::button::ButtonKind;
use systemprompt_ui_components::layout::SectionHeader;
use systemprompt_ui_components::list_row::ListRow;
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, row};
use systemprompt_ui_components::typography;

use super::cards::small;
use super::facts::fact_key;
use super::model::{BrainPage, CoreRead, Dispute, FactAction, FactRow};
use super::proposals::queue;
use super::strings::BrainWords as W;
use super::{BrainIntent, Dispatch, strings};
use crate::drive::ago_words;
use crate::governance::muted_line;

pub(super) const REVIEW_KEY: &str = "brain-review";

fn section(t: &Tokens, key: &str, title: &str, count: usize, rows: Vec<El>) -> El {
    col()
        .key(format!("{REVIEW_KEY}-{key}"))
        .role("region")
        .label(title.to_owned())
        .w_full()
        .gap(t.layout.space.xs)
        .child(
            SectionHeader::new(format!("{key}-head"), title)
                .count(count)
                .build(t),
        )
        .children(rows)
}

fn dispute_row(t: &Tokens, dispute: &Dispute, (size, locale): (SizeClass, Locale)) -> El {
    let said = format!(
        "{}, {}",
        strings::reason(locale, dispute.reason),
        ago_words(locale, dispute.when.ago_ms)
    );
    ListRow::new(
        format!("dispute-{}", dispute.id.as_str()),
        dispute.statement.clone(),
    )
    .subtitle(said)
    .size_class(size)
    .build(t)
}

fn disputes(t: &Tokens, page: &BrainPage, at: (SizeClass, Locale)) -> El {
    let (size, locale) = at;
    let listed: Vec<&Dispute> = match &page.disputes {
        CoreRead::Read(Load::Ready(all)) => all.iter().collect(),
        _ => page.opened.iter().collect(),
    };
    let mut rows: Vec<El> = listed.iter().map(|d| dispute_row(t, d, at)).collect();
    if rows.is_empty() {
        rows.push(muted_line(
            t,
            "disputes-none",
            W::NoDisputes.text(locale),
            size,
        ));
    }
    if matches!(page.disputes, CoreRead::NotAvailable) {
        rows.push(muted_line(
            t,
            "disputes-later",
            W::DisputesLater.text(locale),
            size,
        ));
    }
    section(t, "disputes", W::Disputes.text(locale), listed.len(), rows)
}

fn due_row<S: 'static>(
    t: &Tokens,
    page: &BrainPage,
    fact: &FactRow,
    (size, locale): (SizeClass, Locale),
    send: Dispatch<S>,
) -> El {
    let acting = page.acting_on(&fact.id);
    let held = acting.is_some();
    let id = fact.id.clone();
    let asking = page.removing.as_ref() == Some(&fact.id) && !held;
    let trailing = if asking {
        row()
            .key("retire-answer")
            .gap(t.layout.space.xs)
            .child(small(
                t,
                ("retire-yes", W::Retire.text(locale), ButtonKind::Danger),
                (false, false),
                size,
                (send, BrainIntent::Remove(fact.id.clone())),
            ))
            .child(small(
                t,
                ("retire-no", W::Keep.text(locale), ButtonKind::Ghost),
                (false, false),
                size,
                (send, BrainIntent::KeepFact),
            ))
    } else {
        let confirming = acting == Some(FactAction::Confirm);
        let retiring = acting == Some(FactAction::Retract);
        let mut actions = row().key("due-actions").gap(t.layout.space.xs);
        if fact.can_confirm || fact.status.is_live() {
            actions = actions.child(small(
                t,
                (
                    "reconfirm",
                    W::Reconfirm.text(locale),
                    ButtonKind::Secondary,
                ),
                (held, confirming),
                size,
                (send, BrainIntent::Confirm(fact.id.clone())),
            ));
        }
        if fact.can_remove {
            actions = actions.child(small(
                t,
                ("retire", W::Retire.text(locale), ButtonKind::Ghost),
                (held, retiring),
                size,
                (send, BrainIntent::AskRemove(fact.id.clone())),
            ));
        }
        actions
    };
    let mut item = col()
        .key(format!("due-{}", fact.id.as_str()))
        .w_full()
        .child(
            ListRow::new(fact_key(fact.id.as_str()), fact.statement.clone())
                .subtitle(strings::status(locale, fact.status))
                .trailing(trailing)
                .tall()
                .size_class(size)
                .on_press(move |state: &mut S| send(state, BrainIntent::OpenFact(id.clone())))
                .build(t),
        );
    if asking {
        item = item.child(
            typography::meta(t, size, W::RemoveAsk.text(locale))
                .key("retire-ask")
                .wrap(),
        );
    }
    item
}

pub(super) fn review<S: 'static>(
    t: &Tokens,
    page: &BrainPage,
    (size, locale): (SizeClass, Locale),
    send: Dispatch<S>,
) -> Vec<El> {
    let due = page.due();
    let mut due_rows: Vec<El> = due
        .iter()
        .map(|f| due_row(t, page, f, (size, locale), send))
        .collect();
    if due_rows.is_empty() {
        due_rows.push(muted_line(t, "due-none", W::NothingDue.text(locale), size));
    }
    let open = page.queue.open_count();
    let proposals = if open == 0 {
        muted_line(t, "proposals-none", W::NoProposals.text(locale), size)
    } else {
        queue(t, &page.queue, (size, locale), send)
    };
    vec![
        typography::body(t, size, W::ReviewTitle.text(locale))
            .key("review-title")
            .wrap(),
        disputes(t, page, (size, locale)),
        section(t, "due", W::ReviewDue.text(locale), due.len(), due_rows),
        section(
            t,
            "proposals",
            W::Proposals.text(locale),
            open,
            vec![proposals],
        ),
    ]
}
