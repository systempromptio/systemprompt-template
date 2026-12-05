//! The Review tab: disputes, facts due for review and proposals.

use systemprompt_ui_components::button::ButtonKind;
use systemprompt_ui_components::empty_state::EmptyState;
use systemprompt_ui_components::layout::SectionHeader;
use systemprompt_ui_components::list_row::ListRow;
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, row};
use systemprompt_ui_components::typography;

use super::cards::small;
use super::disputes::disputes;
use super::facts::fact_key;
use super::model::{BrainPage, FactAction, FactRow};
use super::page::intro;
use super::proposals::queue;
use super::strings::BrainWords as W;
use super::{BrainHost, BrainIntent, Dispatch, strings};

pub(super) const REVIEW_KEY: &str = "brain-review";

pub(super) fn empty_line(t: &Tokens, key: &str, words: &str) -> El {
    row()
        .key(format!("{key}-row"))
        .w_full()
        .px(t.layout.space.md)
        .py(t.layout.space.xs)
        .child(EmptyState::new(key.to_owned(), words.to_owned()).build(t))
}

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

#[expect(
    clippy::too_many_lines,
    reason = "one element tree or match, read top to bottom"
)]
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
        if fact.can_govern && (fact.can_confirm || fact.status.is_live()) {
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
    host: BrainHost<S>,
) -> Vec<El> {
    let send = host.send;
    let due = page.due();
    let mut due_rows: Vec<El> = due
        .iter()
        .map(|f| due_row(t, page, f, (size, locale), send))
        .collect();
    if due_rows.is_empty() {
        due_rows.push(empty_line(t, "due-none", W::NothingDue.text(locale)));
    }
    let (open_disputes, dispute_rows) = disputes(t, page, (size, locale), host);
    let mut out = vec![
        intro(t, "review-intro", W::ReviewTitle.text(locale), size),
        section(
            t,
            "disputes",
            W::Disputes.text(locale),
            open_disputes,
            dispute_rows,
        ),
        section(t, "due", W::ReviewDue.text(locale), due.len(), due_rows),
    ];
    if page.admin {
        let open = page.queue.open_count();
        let proposals = if open == 0 {
            empty_line(t, "proposals-none", W::NoProposals.text(locale))
        } else {
            queue(t, page, (size, locale), send)
        };
        out.push(section(
            t,
            "proposals",
            W::Proposals.text(locale),
            open,
            vec![proposals],
        ));
    }
    out
}
