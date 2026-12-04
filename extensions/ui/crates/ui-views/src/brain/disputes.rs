//! The open disputes of the Review tab, each resolvable by an administrator.

use systemprompt_screens::brain::Load;
use systemprompt_ui_components::button::ButtonKind;
use systemprompt_ui_components::card::Card;
use systemprompt_ui_components::list_row::ListRow;
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::notice::{Callout, CalloutTone};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::text_field::TextFieldProps;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col};
use systemprompt_ui_components::typography;

use super::cards::small;
use super::model::{BrainPage, Dispute, Resolution, Resolving};
use super::page::read_state;
use super::strings::{BrainWords as W, MoreWords as M};
use super::{BrainHost, BrainIntent, strings};
use crate::drive::ago_words;
use crate::governance::muted_line;

const LOADING_ROWS: usize = 2;

fn resolve_form<S: 'static>(
    t: &Tokens,
    resolving: &Resolving,
    (size, locale): (SizeClass, Locale),
    host: BrainHost<S>,
) -> El {
    let send = host.send;
    let note = TextFieldProps::new("resolve-note", M::ResolveNote.text(locale)).view(
        t,
        &resolving.note,
        host.note,
    );
    let held = resolving.sending.is_some();
    let choice = |outcome: Resolution, key: &str, words: M, kind: ButtonKind| {
        let busy = resolving.sending == Some(outcome);
        let label = if busy { M::Resolving } else { words };
        small(
            t,
            (key, label.text(locale), kind),
            (held, busy),
            size,
            (send, BrainIntent::Resolve(outcome)),
        )
    };
    let mut body = col()
        .key("resolve-body")
        .w_full()
        .gap(t.layout.space.sm)
        .child(
            typography::body(t, size, M::ResolveAsk.text(locale))
                .key("resolve-ask")
                .wrap(),
        )
        .child(note);
    if let Some(failure) = resolving.refused {
        body = body.child(
            Callout::new(
                "resolve-refused",
                CalloutTone::Danger,
                M::ResolveRefused.text(locale),
                strings::failure(locale, failure),
            )
            .next_step(strings::next(locale, failure))
            .size_class(size)
            .build(t),
        );
    }
    Card::new(format!("resolve-{}", resolving.id.as_str()))
        .child(body)
        .action(choice(
            Resolution::Upheld,
            "resolve-upheld",
            M::Uphold,
            ButtonKind::Danger,
        ))
        .action(choice(
            Resolution::Dismissed,
            "resolve-dismissed",
            M::Dismiss,
            ButtonKind::Secondary,
        ))
        .action(small(
            t,
            ("resolve-cancel", M::Cancel.text(locale), ButtonKind::Ghost),
            (held, false),
            size,
            (send, BrainIntent::CancelResolve),
        ))
        .build(t)
}

fn dispute_row<S: 'static>(
    t: &Tokens,
    page: &BrainPage,
    dispute: &Dispute,
    (size, locale): (SizeClass, Locale),
    host: BrainHost<S>,
) -> El {
    let send = host.send;
    let fact = dispute.fact.clone();
    let said = M::DisputeSaid.say(
        locale,
        &[
            ("kind", page.kind_name(&dispute.kind)),
            ("reason", &dispute.reason),
        ],
    );
    let mut built = ListRow::new(
        format!("dispute-{}", dispute.id.as_str()),
        dispute.statement.clone(),
    )
    .subtitle(said)
    .meta(ago_words(locale, dispute.when.ago_ms))
    .tall()
    .size_class(size)
    .on_press(move |state: &mut S| send(state, BrainIntent::OpenFact(fact.clone())));
    let open = page.resolving.as_ref().filter(|r| r.id == dispute.id);
    if dispute.can_resolve && open.is_none() {
        built = built.trailing(small(
            t,
            (
                &format!("resolve-open-{}", dispute.id.as_str()),
                M::Resolve.text(locale),
                ButtonKind::Secondary,
            ),
            (false, false),
            size,
            (send, BrainIntent::AskResolve(dispute.id.clone())),
        ));
    }
    let mut item = col()
        .key(format!("dispute-item-{}", dispute.id.as_str()))
        .w_full()
        .gap(t.layout.space.xs)
        .child(built.build(t).description(dispute.when.absolute.clone()));
    if let Some(resolving) = open {
        item = item.child(resolve_form(t, resolving, (size, locale), host));
    }
    item
}

pub(super) fn disputes<S: 'static>(
    t: &Tokens,
    page: &BrainPage,
    (size, locale): (SizeClass, Locale),
    host: BrainHost<S>,
) -> (usize, Vec<El>) {
    if let Some(state) = read_state(
        t,
        "brain-disputes",
        &page.disputes,
        (size, locale),
        (LOADING_ROWS, host.send),
    ) {
        return (0, vec![state]);
    }
    let Load::Ready(listed) = &page.disputes else {
        return (0, Vec::new());
    };
    if listed.is_empty() {
        return (
            0,
            vec![muted_line(
                t,
                "disputes-none",
                W::NoDisputes.text(locale),
                size,
            )],
        );
    }
    (
        listed.len(),
        listed
            .iter()
            .map(|d| dispute_row(t, page, d, (size, locale), host))
            .collect(),
    )
}
