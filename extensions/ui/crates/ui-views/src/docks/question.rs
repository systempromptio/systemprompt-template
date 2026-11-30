//! The question dock: the assistant's question, its options as one focus
//! group (arrows move, a digit or Enter picks, a single-choice pick answers
//! at once), the person's own answer where the question takes one, and Skip
//! and Answer.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::feedback::{Banner, Tone};
use systemprompt_ui_components::motion;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, LiveRegion, col, el, row, text};
use systemprompt_ui_components::theme::rune_kit::TextInput;

use super::{AnswerPhase, DockHost, DockIntent, PendingQuestion, option_ref, strings};
use crate::look::key_hints;
use crate::transcript::{RowRef, explain};
use systemprompt_ui_components::palette::keycaps;

fn option_row<S: 'static>(
    t: &Tokens,
    q: &PendingQuestion,
    i: usize,
    size: SizeClass,
    host: DockHost<S>,
) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    let Some(question) = q.current() else {
        return el();
    };
    let option = &question.options[i];
    let picked = q.picked(i);
    let row_ref = option_ref(&q.call, i);
    let (send, call, single) = (host.send, RowRef(q.call.clone()), !question.multiple);
    let mut copy = col().grow(1.0).shrink().gap(s.none).child(
        text(option.label.clone())
            .font(k.ty.ui_medium)
            .color(k.c.text_base)
            .wrap()
            .w_full()
            .a11y_hidden(),
    );
    if !option.description.trim().is_empty() {
        copy = copy.child(
            text(option.description.clone())
                .font(k.ty.small)
                .color(k.c.text_muted)
                .wrap()
                .w_full()
                .a11y_hidden(),
        );
    }
    let mut r = row()
        .key(row_ref.0.clone())
        .role(if single { "radio" } else { "checkbox" })
        .label(option.label.clone())
        .description(option.description.clone())
        .checked(picked)
        .focusable(true)
        .focus_selected(picked || (i == 0 && q.chosen.get(q.at).is_none_or(|set| set.is_empty())))
        .w_full()
        .min_h(crate::frame::hit_target(t, size))
        .px(s.sm)
        .py(s.xs)
        .gap(s.sm)
        .center_y()
        .radius(k.radius.md)
        .hover_fill(k.c.hover)
        .on_press(move |state: &mut S| {
            send(state, DockIntent::ToggleOption(row_ref.clone()));
            if single {
                send(state, DockIntent::Answer(call.clone()));
            }
        });
    if i < 9 {
        r = r.child(keycaps(t, &(i + 1).to_string()));
    }
    r = r.child(copy);
    if picked {
        r = r.fill(t.colors.accent_subtle);
    }
    motion::pressable(t, r)
}

fn own_answer<S: 'static>(t: &Tokens, q: &PendingQuestion, host: DockHost<S>) -> El {
    let (lens, send) = (host.state, host.send);
    let (edit_call, key_call) = (q.call.clone(), RowRef(q.call.clone()));
    TextInput::new(&q.text)
        .placeholder(strings::OWN_PLACEHOLDER)
        .label(strings::OWN_ANSWER)
        .width(None)
        .on_edit(move |state: &mut S| lens(state).text_mut(&edit_call))
        .on_key(
            move |state: &mut S, ev: &systemprompt_ui_components::theme::rune::KeyEvent, _| {
                if ev.key == systemprompt_ui_components::theme::rune::Key::Enter {
                    send(state, DockIntent::Answer(key_call.clone()));
                    return true;
                }
                false
            },
        )
        .build(&t.kit)
        .key(format!("dock-own-{}", q.call))
        .w_full()
}

fn actions<S: 'static>(t: &Tokens, q: &PendingQuestion, size: SizeClass, host: DockHost<S>) -> El {
    let s = &t.layout.space;
    let send = host.send;
    let hit = crate::frame::hit_target(t, size);
    let (skip, answer) = (RowRef(q.call.clone()), RowRef(q.call.clone()));
    let grow = |el: El| if size.is_compact() { el.grow(1.0) } else { el };
    let label = if q.is_last() {
        strings::ANSWER
    } else {
        strings::NEXT_QUESTION
    };
    let mut r = row()
        .key("dock-question-actions")
        .w_full()
        .gap(s.sm)
        .center_y();
    if !size.is_compact() {
        let hints: &[(&str, &str)] = &[("1", strings::PICK), ("Esc", strings::SKIP)];
        r = r.child(key_hints(t, hints)).child(row().grow(1.0));
    }
    r.child(grow(
        ButtonProps::new(format!("skip-{}", q.call), strings::SKIP)
            .kind(ButtonKind::Secondary)
            .disabled(q.phase.in_flight())
            .view(t, move |state: &mut S| {
                send(state, DockIntent::Dismiss(skip.clone()))
            })
            .min_h(hit),
    ))
    .child(grow(
        ButtonProps::new(format!("answer-{}", q.call), label)
            .kind(ButtonKind::Primary)
            .busy(matches!(q.phase, AnswerPhase::Sending))
            .disabled(!q.can_answer())
            .view(t, move |state: &mut S| {
                send(state, DockIntent::Answer(answer.clone()))
            })
            .min_h(hit),
    ))
}

fn status(t: &Tokens, q: &PendingQuestion) -> Option<El> {
    let k = &t.kit;
    match &q.phase {
        AnswerPhase::Asking => None,
        AnswerPhase::Sending | AnswerPhase::Skipping => {
            let words = if matches!(q.phase, AnswerPhase::Skipping) {
                strings::SKIPPING
            } else {
                strings::SENDING
            };
            Some(motion::reflow(
                t,
                text(words)
                    .key("dock-question-sending")
                    .role("status")
                    .font(k.ty.small)
                    .color(k.c.text_muted)
                    .live_region(LiveRegion::Polite),
            ))
        },
        AnswerPhase::Refused { cause } => Some(
            Banner::new(
                "dock-question-refused",
                Tone::Danger,
                explain(cause, strings::NEXT_ANSWER),
            )
            .build(t)
            .live_region(LiveRegion::Assertive),
        ),
    }
}

pub fn question_dock<S: 'static>(
    t: &Tokens,
    q: &PendingQuestion,
    size: SizeClass,
    host: DockHost<S>,
) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    let Some(question) = q.current() else {
        return el().key(format!("dock-question-{}", q.call));
    };
    let mut head = row().key("dock-question-header").w_full().gap(s.sm).child(
        text(strings::QUESTION)
            .key("dock-question-heading")
            .role("heading")
            .level(2)
            .font(k.ty.ui_medium)
            .color(k.c.text_base)
            .grow(1.0),
    );
    if q.questions.len() > 1 {
        head = head.child(
            text(strings::of(q.at + 1, q.questions.len()))
                .key("dock-question-count")
                .font(k.ty.small)
                .color(k.c.text_muted),
        );
    }
    let options = col()
        .key(format!("dock-options-{}", q.call))
        .role(if question.multiple {
            "group"
        } else {
            "radiogroup"
        })
        .label(strings::OPTIONS)
        .focus_group()
        .w_full()
        .gap(s.xxs)
        .children((0..question.options.len()).map(|i| option_row(t, q, i, size, host)));
    let mut body = col()
        .key(format!("dock-question-{}", q.call))
        .w_full()
        .gap(s.sm)
        .child(head)
        .child(
            text(question.question.trim().to_owned())
                .key("dock-question-text")
                .font(k.ty.body_medium)
                .color(k.c.text_base)
                .wrap()
                .w_full(),
        )
        .child(options);
    if q.free_text {
        body = body.child(own_answer(t, q, host));
    }
    body.children(status(t, q)).child(actions(t, q, size, host))
}
