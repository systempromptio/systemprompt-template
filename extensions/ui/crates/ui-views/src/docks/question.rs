//! The question dock: the assistant's question, its options as one focus
//! group (arrows move, a digit or Enter picks, a single-choice pick answers
//! at once), the person's own answer where the question takes one, and Skip
//! and Answer. While an answer is sent, Answer carries the kit spinner, Skip
//! is disabled and a status line says so to screen readers.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::motion;
use systemprompt_ui_components::notice::{Callout, CalloutTone};
use systemprompt_ui_components::shortcut::Keycaps;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, Key, KeyEvent, LiveRegion, Tx, col, el, row};
use systemprompt_ui_components::theme::rune_kit::TextInput;
use systemprompt_ui_components::typography::{self, TextRole};

use super::{AnswerPhase, DockHost, DockIntent, PendingQuestion, option_ref, strings};
use crate::pickers::sheet::hints;
use crate::transcript::RowRef;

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
    let first = i == 0 && q.chosen.get(q.at).is_none_or(|set| set.is_empty());
    let mut r = row()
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
        .radius(k.radius.md)
        .hover_fill(k.c.hover)
        .on_press(move |state: &mut S| {
            send(state, DockIntent::ToggleOption(row_ref.clone()));
            if single {
                send(state, DockIntent::Answer(call.clone()));
            }
        });
    if i < 9 && !size.is_compact() {
        r = r.child(Keycaps::new((i + 1).to_string()).build(t));
    }
    r = r.child(copy);
    if picked {
        r = r.fill(t.colors.interaction_selected);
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
        .disabled(q.phase.in_flight())
        .on_edit(move |state: &mut S| lens(state).text_mut(&edit_call))
        .on_key(move |state: &mut S, ev: &KeyEvent, _: &mut Tx| {
            if ev.key == Key::Enter {
                send(state, DockIntent::Answer(key_call.clone()));
                return true;
            }
            false
        })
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
    let sending = matches!(q.phase, AnswerPhase::Sending);
    let disabled = !q.can_answer();
    // Why: a disabled Answer is the neutral button in the kit's disabled
    // state, as the composer's disabled Send is; busy, it stays the primary
    // with the spinner in it.
    let kind = if disabled && !sending {
        ButtonKind::Secondary
    } else {
        ButtonKind::Primary
    };
    let mut r = row()
        .key("dock-question-actions")
        .w_full()
        .gap(s.sm)
        .center_y();
    if !size.is_compact() {
        let keys: &[(&str, &str)] = &[("1", strings::PICK), ("Escape", strings::SKIP)];
        r = r
            .child(hints(t, size, "key-hints", keys))
            .child(row().grow(1.0));
    }
    r.child(grow(
        ButtonProps::new(format!("skip-{}", q.call), strings::SKIP)
            .kind(ButtonKind::Secondary)
            .busy(matches!(q.phase, AnswerPhase::Skipping))
            .disabled(q.phase.in_flight())
            .view(t, move |state: &mut S| {
                send(state, DockIntent::Dismiss(skip.clone()))
            })
            .min_h(hit),
    ))
    .child(grow(
        ButtonProps::new(format!("answer-{}", q.call), label)
            .kind(kind)
            .busy(sending)
            .disabled(disabled)
            .view(t, move |state: &mut S| {
                send(state, DockIntent::Answer(answer.clone()))
            })
            .min_h(hit),
    ))
}

// Why: the in-flight line keeps its place while the question is open, empty
// when nothing is in flight, so sending moves nothing around it.
fn status(t: &Tokens, q: &PendingQuestion, size: SizeClass) -> El {
    let words = match &q.phase {
        AnswerPhase::Sending => strings::SENDING,
        AnswerPhase::Skipping => strings::SKIPPING,
        AnswerPhase::Asking | AnswerPhase::Refused { .. } => "",
    };
    let line = typography::meta(t, size, words);
    let min = TextRole::Meta.style(t, size).line_px();
    line.key("dock-question-sending")
        .role("status")
        .min_h(min)
        .live_region(LiveRegion::Polite)
}

fn refused(t: &Tokens, q: &PendingQuestion, size: SizeClass) -> Option<El> {
    let AnswerPhase::Refused { cause } = &q.phase else {
        return None;
    };
    let el = Callout::new(
        "dock-question-refused",
        CalloutTone::Danger,
        strings::REFUSED_TITLE,
        cause.clone(),
    )
    .next_step(strings::NEXT_ANSWER)
    .size_class(size)
    .build(t)
    .live_region(LiveRegion::Assertive);
    Some(motion::reflow(t, el))
}

pub fn question_dock<S: 'static>(
    t: &Tokens,
    q: &PendingQuestion,
    size: SizeClass,
    host: DockHost<S>,
) -> El {
    let s = &t.layout.space;
    let Some(question) = q.current() else {
        return el().key(format!("dock-question-{}", q.call));
    };
    let mut head = row().key("dock-question-header").w_full().gap(s.sm).child(
        typography::meta(t, size, strings::QUESTION)
            .key("dock-question-heading")
            .role("heading")
            .level(2)
            .grow(1.0),
    );
    if q.questions.len() > 1 {
        head = head.child(
            typography::meta(t, size, strings::of(q.at + 1, q.questions.len()))
                .key("dock-question-count"),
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
        .busy(q.phase.in_flight())
        .child(head)
        .child(
            typography::item_title(t, size, question.question.trim().to_owned())
                .key("dock-question-text")
                .wrap()
                .w_full(),
        )
        .child(options);
    if q.free_text {
        body = body.child(own_answer(t, q, host));
    }
    body.children(refused(t, q, size))
        .child(status(t, q, size))
        .child(actions(t, q, size, host))
}
