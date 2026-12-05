//! A question in the composer's place: the assistant's question, its
//! options as one focus group (arrows move, a digit or Enter picks, a
//! single-choice pick answers at once), the person's own answer where the
//! question takes one, and Answer (the primary) and Skip. While an answer
//! is sent, Answer is busy, Skip is held and a status line says so to
//! screen readers.

use systemprompt_ui_components::dock_frame::FrameActionKind;
use systemprompt_ui_components::notice::{Callout, CalloutTone, InlineNotice};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::text_field::TextFieldProps;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, Key, KeyEvent, LiveRegion, Tx, col, el, row};
use systemprompt_ui_components::typography::{self, TextRole};

use super::frame::{Held, act, hint};
use super::strings::DockWords as W;
use super::{AnswerPhase, DockHost, DockIntent, PendingQuestion, option_ref};
use systemprompt_ui_components::locale::{Catalogue, Locale};

use crate::transcript::RowRef;

#[expect(
    clippy::many_single_char_names,
    reason = "a rectangle reads as x, y, w and h"
)]
fn option_row<S: 'static>(
    t: &Tokens,
    q: &PendingQuestion,
    i: usize,
    size: SizeClass,
    host: DockHost<S>,
) -> El {
    let kit = &t.kit;
    let s = &t.layout.space;
    let Some(question) = q.current() else {
        return el();
    };
    let option = &question.options[i];
    let picked = q.picked(i);
    let row_ref = option_ref(&q.call, i);
    let (send, call, single) = (host.send, RowRef(q.call.clone()), !question.multiple);
    let mut copy = col().grow(1.0).shrink().gap(s.none).child(
        typography::body_strong(t, size, option.label.clone())
            .wrap()
            .w_full()
            .a11y_hidden(),
    );
    if !option.description.trim().is_empty() {
        copy = copy.child(
            typography::meta(t, size, option.description.clone())
                .wrap()
                .w_full()
                .a11y_hidden(),
        );
    }
    let first = i == 0
        && q.chosen
            .get(q.at)
            .is_none_or(std::collections::BTreeSet::is_empty);
    let mut entry = row()
        .key(row_ref.0.clone())
        .role(if single { "radio" } else { "checkbox" })
        .label(option.label.clone())
        .description(option.description.clone())
        .checked(picked)
        .disabled(q.phase.in_flight())
        .focusable(true)
        .focus_selected(picked || first)
        .w_full()
        .min_h(crate::frame::hit_target(t, size))
        .px(s.sm)
        .py(s.xs)
        .gap(s.sm)
        .center_y()
        .radius(kit.radius.md)
        .hover_fill(kit.c.hover)
        .on_press(move |state: &mut S| {
            send(state, DockIntent::ToggleOption(row_ref.clone()));
            if single {
                send(state, DockIntent::Answer(call.clone()));
            }
        });
    if i < 9 && !size.is_compact() {
        entry = entry.shortcut_hint((i + 1).to_string());
    }
    entry = entry.child(copy);
    if picked {
        entry = entry.fill(t.colors.interaction_selected);
    }
    entry
}

fn own_answer<S: 'static>(t: &Tokens, l: Locale, q: &PendingQuestion, host: DockHost<S>) -> El {
    let (lens, send) = (host.state, host.send);
    let (edit_call, key_call) = (q.call.clone(), RowRef(q.call.clone()));
    let mut field = TextFieldProps::new(format!("dock-own-{}", q.call), W::OwnAnswer.text(l))
        .labelless()
        .placeholder(W::OwnPlaceholder.text(l))
        .disabled(q.phase.in_flight());
    // Why: with no option to pick, the field is the only thing to act on.
    if q.current().is_some_and(|x| x.options.is_empty()) {
        field = field.autofocus();
    }
    field.view_with(
        t,
        &q.text,
        move |state: &mut S| lens(state).text_mut(&edit_call),
        // Why: a held Enter never answers.
        move |input| {
            input.on_key(move |state: &mut S, ev: &KeyEvent, tx: &mut Tx| {
                if ev.key != Key::Enter {
                    return false;
                }
                if !tx.key_repeat() {
                    send(state, DockIntent::Answer(key_call.clone()));
                }
                true
            })
        },
    )
}

// Why: the in-flight line keeps its place while the question is open, empty
// when nothing is in flight, so sending moves nothing around it.
fn status(t: &Tokens, l: Locale, q: &PendingQuestion, size: SizeClass) -> El {
    let words = match &q.phase {
        AnswerPhase::Sending => W::Sending.text(l),
        AnswerPhase::Skipping => W::Skipping.text(l),
        AnswerPhase::Asking | AnswerPhase::Refused { .. } => "",
    };
    let line = typography::meta(t, size, words);
    let min = TextRole::Meta.style(t, size).line_px();
    line.key("dock-question-sending")
        .role("status")
        .min_h(min)
        .live_region(LiveRegion::Polite)
}

fn refused(t: &Tokens, l: Locale, q: &PendingQuestion, size: SizeClass) -> Option<El> {
    let AnswerPhase::Refused { cause } = &q.phase else {
        return None;
    };
    let el = Callout::new(
        "dock-question-refused",
        CalloutTone::Danger,
        W::RefusedTitle.text(l),
        cause.clone(),
    )
    .next_step(W::NextAnswer.text(l))
    .size_class(size)
    .build(t)
    .live_region(LiveRegion::Assertive);
    Some(el)
}

fn actions<S: 'static>(q: &PendingQuestion, host: DockHost<S>, held: &mut Held) {
    let l = held.locale;
    let call = RowRef(q.call.clone());
    let label = if q.is_last() {
        W::Answer.text(l)
    } else {
        W::NextQuestion.text(l)
    };
    held.actions.push(
        act(
            format!("answer-{}", q.call),
            label,
            FrameActionKind::Primary,
            host,
            DockIntent::Answer(call.clone()),
        )
        .keys("Enter")
        .busy(matches!(q.phase, AnswerPhase::Sending))
        .disabled(!q.can_answer()),
    );
    held.actions.push(
        act(
            format!("skip-{}", q.call),
            W::Skip.text(l),
            FrameActionKind::Quiet,
            host,
            DockIntent::Dismiss(call),
        )
        .busy(matches!(q.phase, AnswerPhase::Skipping))
        .disabled(q.phase.in_flight()),
    );
    held.hints.push(hint("Enter", label));
}

pub(super) fn held<S: 'static>(
    (t, l): (&Tokens, Locale),
    q: &PendingQuestion,
    offline: bool,
    size: SizeClass,
    host: DockHost<S>,
) -> Held {
    let s = &t.layout.space;
    let mut held = Held::new(l, W::Question.text(l));
    held.busy = q.phase.in_flight();
    if q.questions.len() > 1 {
        held.lead = Some(W::QuestionOf.say(
            l,
            &[
                ("at", &(q.at + 1).to_string()),
                ("total", &q.questions.len().to_string()),
            ],
        ));
    }
    let Some(question) = q.current() else {
        return held;
    };
    let options = col()
        .key(format!("dock-options-{}", q.call))
        .role(if question.multiple {
            "group"
        } else {
            "radiogroup"
        })
        .label(W::Options.text(l))
        .focus_group()
        .w_full()
        .gap(s.xxs)
        .children((0..question.options.len()).map(|i| option_row(t, q, i, size, host)));
    held.body.push(
        typography::item_title(t, size, question.question.trim().to_owned())
            .key("dock-question-text")
            .wrap()
            .w_full(),
    );
    if !question.options.is_empty() {
        held.body.push(options);
    }
    if q.takes_own_words() {
        held.body.push(own_answer(t, l, q, host));
    }
    held.body.extend(refused(t, l, q, size));
    held.body.push(status(t, l, q, size));
    if offline {
        held.body.push(
            InlineNotice::new("dock-offline", W::Offline.text(l))
                .size_class(size)
                .build(t),
        );
    }
    actions(q, host, &mut held);
    held
}
