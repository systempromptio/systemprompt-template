//! The open fact's actions and the reason recall gives or holds it back.

use systemprompt_ui_components::button::ButtonKind;
use systemprompt_ui_components::layout::SectionHeader;
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::notice::{Callout, CalloutTone};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::skeleton::Skeleton;
use systemprompt_ui_components::table::figure;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, row};
use systemprompt_ui_components::typography;

use systemprompt_screens::brain::Load;

use super::cards::small;
use super::detail_edit::{editor, erasure, governing};
use super::model::{DisputeReason, FactAction, FactActs, FactRow, WhyBody};
use super::strings::{BrainWords as W, MoreWords as M};
use super::{BrainHost, BrainIntent, Dispatch, strings};
use crate::drive::pair;

const WHY_LINES: usize = 2;

pub(super) fn why(
    t: &Tokens,
    why: &Load<WhyBody>,
    (size, locale): (SizeClass, Locale),
) -> Option<El> {
    let s = &t.layout.space;
    let body = match why {
        Load::Idle => return None,
        Load::Loading => Skeleton::new("why-lines", W::WhyLoading.text(locale))
            .lines(WHY_LINES)
            .build(t),
        Load::Failed(failure) => {
            typography::meta(t, size, strings::failure(locale, *failure)).wrap()
        },
        Load::Ready(why) => {
            let said = why.withheld.map_or_else(
                || W::WhyRecalled.text(locale).to_owned(),
                |reason| strings::why_withheld(locale, reason),
            );
            let names = strings::terms(locale);
            col()
                .key("why-body")
                .w_full()
                .gap(s.xxs)
                .child(typography::body(t, size, said).key("why-said").wrap())
                .children(names.iter().zip(why.terms.iter()).enumerate().map(
                    |(i, (name, value))| {
                        pair(t, format!("why-term-{i}"), (name, &figure(*value)), size)
                    },
                ))
        },
    };
    Some(
        col()
            .key("fact-why")
            .w_full()
            .gap(s.xxs)
            .child(SectionHeader::new("why-head", W::Why.text(locale)).build(t))
            .child(body),
    )
}

pub(super) fn asking(
    t: &Tokens,
    (key, ask): (&str, &str),
    answers: Vec<El>,
    size: SizeClass,
) -> El {
    col()
        .key(key.to_owned())
        .w_full()
        .gap(t.layout.space.xs)
        .child(typography::meta(t, size, ask).key("ask").wrap())
        .child(
            row()
                .key("answers")
                .gap(t.layout.space.xs)
                .flex_wrap()
                .children(answers),
        )
}

fn reasons<S: 'static>(
    t: &Tokens,
    fact: &FactRow,
    (size, locale): (SizeClass, Locale),
    send: Dispatch<S>,
) -> El {
    let mut answers: Vec<El> = DisputeReason::ALL
        .iter()
        .enumerate()
        .map(|(i, reason)| {
            small(
                t,
                (
                    &format!("dispute-{i}"),
                    strings::reason(locale, *reason),
                    ButtonKind::Secondary,
                ),
                (false, false),
                size,
                (send, BrainIntent::Dispute(fact.id.clone(), *reason)),
            )
        })
        .collect();
    answers.push(small(
        t,
        ("dispute-no", W::Keep.text(locale), ButtonKind::Ghost),
        (false, false),
        size,
        (send, BrainIntent::KeepFact),
    ));
    asking(
        t,
        ("dispute-ask", W::DisputeAsk.text(locale)),
        answers,
        size,
    )
}

fn removal<S: 'static>(
    t: &Tokens,
    fact: &FactRow,
    (size, locale): (SizeClass, Locale),
    send: Dispatch<S>,
) -> El {
    let answers = vec![
        small(
            t,
            ("remove-yes", W::Remove.text(locale), ButtonKind::Danger),
            (false, false),
            size,
            (send, BrainIntent::Remove(fact.id.clone())),
        ),
        small(
            t,
            ("remove-no", W::Keep.text(locale), ButtonKind::Ghost),
            (false, false),
            size,
            (send, BrainIntent::KeepFact),
        ),
    ];
    asking(t, ("remove-ask", W::RemoveAsk.text(locale)), answers, size)
}

fn buttons<S: 'static>(
    t: &Tokens,
    fact: &FactRow,
    acting: Option<FactAction>,
    (size, locale): (SizeClass, Locale),
    send: Dispatch<S>,
) -> Vec<El> {
    let held = acting.is_some();
    let id = || fact.id.clone();
    let mut out = Vec::new();
    if fact.can_confirm {
        let busy = acting == Some(FactAction::Confirm);
        let label = if busy { W::Confirming } else { W::Confirm };
        out.push(small(
            t,
            ("act-confirm", label.text(locale), ButtonKind::Primary),
            (held, busy),
            size,
            (send, BrainIntent::Confirm(id())),
        ));
    }
    if fact.can_remove {
        let pin = if fact.pinned { W::Unpin } else { W::Pin };
        let busy = matches!(acting, Some(FactAction::Pin | FactAction::Unpin));
        out.push(small(
            t,
            ("act-pin", pin.text(locale), ButtonKind::Ghost),
            (held, busy),
            size,
            (send, BrainIntent::TogglePin(id())),
        ));
    }
    if fact.can_dispute() {
        let busy = matches!(acting, Some(FactAction::Dispute(_)));
        let label = if busy { W::Disputing } else { W::Dispute };
        out.push(small(
            t,
            ("act-dispute", label.text(locale), ButtonKind::Ghost),
            (held, busy),
            size,
            (send, BrainIntent::AskDispute(id())),
        ));
    }
    if fact.can_remove {
        let busy = acting == Some(FactAction::Retract);
        let label = if busy { W::Removing } else { W::Remove };
        out.push(small(
            t,
            ("act-remove", label.text(locale), ButtonKind::Ghost),
            (held, busy),
            size,
            (send, BrainIntent::AskRemove(id())),
        ));
    }
    out
}

fn ordered(mut plain: Vec<El>, mut governing: Vec<El>, (removes, erases): (bool, bool)) -> Vec<El> {
    let erase = erases.then(|| governing.pop()).flatten();
    let remove = removes.then(|| plain.pop()).flatten();
    plain.extend(governing);
    plain.extend(remove);
    plain.extend(erase);
    plain
}

pub(super) fn acts<S: 'static>(
    t: &Tokens,
    acts: &FactActs,
    (size, locale): (SizeClass, Locale),
    host: BrainHost<S>,
) -> Option<El> {
    let send = host.send;
    let fact = acts.row.as_ref()?;
    let mut root = col()
        .key("fact-acts")
        .w_full()
        .gap(t.layout.space.xs)
        .child(
            SectionHeader::new(
                "acts-head",
                if acts.editing.is_some() {
                    M::EditFields.text(locale)
                } else {
                    W::Actions.text(locale)
                },
            )
            .build(t),
        );
    if let Some(failure) = acts.refused {
        root = root.child(
            Callout::new(
                "refused",
                CalloutTone::Danger,
                W::ChangeRefusedTitle.text(locale),
                strings::failure(locale, failure),
            )
            .next_step(W::NextChangeRefused.text(locale))
            .size_class(size)
            .build(t),
        );
    }
    let asking_now = acts.acting.is_none();
    let asked = || {
        if acts.disputing && asking_now {
            reasons(t, fact, (size, locale), send)
        } else if acts.removing && asking_now {
            removal(t, fact, (size, locale), send)
        } else if acts.erasing && asking_now {
            erasure(t, fact, (size, locale), send)
        } else {
            row()
                .key("act-row")
                .gap(t.layout.space.xs)
                .flex_wrap()
                .children(ordered(
                    buttons(t, fact, acts.acting, (size, locale), send),
                    governing(t, acts, fact, (size, locale), send),
                    (fact.can_remove, acts.can_erase),
                ))
        }
    };
    let body = acts
        .editing
        .as_ref()
        .map_or_else(asked, |form| editor(t, form, (size, locale), host));
    Some(root.child(body))
}
