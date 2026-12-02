//! The viewer's parts below its head: the question a run waits on with a
//! press per choice, the reply field that continues a finished run, and the
//! conversation (the transcript views for a session, otherwise the result
//! and the log on demand).

use systemprompt_ui_components::button::ButtonKind;
use systemprompt_ui_components::locale::Catalogue;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::text_field::TextFieldProps;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, TextEdit, col, row};
use systemprompt_ui_components::typography;

use super::frame::press;
use super::words::RunViewWords as W;
use super::{RunAction, RunConversation, RunFacts, RunQuestion, RunViewIntent, RunViewModel};
use crate::transcript::{TranscriptHost, TranscriptState, transcript};

type Send<S> = fn(&mut S, RunViewIntent);

pub(super) fn question<S: 'static>(
    t: &Tokens,
    model: &RunViewModel,
    asked: &RunQuestion,
    (size, send): (SizeClass, Send<S>),
) -> El {
    let l = model.locale;
    let answering = model.busy == Some(RunAction::Answer);
    let choices = row()
        .key("run-view-choices")
        .w_full()
        .gap(t.layout.space.xs)
        .flex_wrap()
        .children(asked.choices.iter().enumerate().map(|(i, choice)| {
            press(
                t,
                (
                    &format!("run-view-choice-{i}"),
                    choice,
                    ButtonKind::Secondary,
                ),
                (model.busy.is_some(), answering),
                size,
                (send, RunViewIntent::Answer(i)),
            )
        }));
    col()
        .key(format!("run-view-question-{}", asked.id))
        .role("group")
        .label(W::Question.text(l))
        .w_full()
        .gap(t.layout.space.xs)
        .child(typography::meta(t, size, W::Question.text(l)).key("run-view-question-title"))
        .child(
            typography::body(t, size, asked.text.clone())
                .key("run-view-question-text")
                .wrap(),
        )
        .child(choices)
}

pub(super) fn reply<S: 'static>(
    t: &Tokens,
    model: &RunViewModel,
    (edit, lens, send): (&TextEdit, fn(&mut S) -> &mut TextEdit, Send<S>),
    size: SizeClass,
) -> El {
    let l = model.locale;
    let sending = model.busy == Some(RunAction::Reply);
    let empty = edit.text.trim().is_empty();
    let field = TextFieldProps::new("run-view-reply", W::Reply.text(l))
        .placeholder(W::ReplyHint.text(l))
        .disabled(sending)
        .view(t, edit, lens);
    col()
        .key("run-view-reply-stage")
        .w_full()
        .gap(t.layout.space.xs)
        .child(field)
        .child(
            row()
                .key("run-view-reply-actions")
                .w_full()
                .justify_end()
                .child(press(
                    t,
                    (
                        "run-view-reply-send",
                        W::SendReply.text(l),
                        ButtonKind::Primary,
                    ),
                    (empty, sending),
                    size,
                    (send, RunViewIntent::SendReply),
                )),
        )
}

fn result(t: &Tokens, model: &RunViewModel, run: &RunFacts, size: SizeClass) -> El {
    let l = model.locale;
    let words = match &run.result {
        Some(text) => text.clone(),
        None if run.row.state.is_live() => W::Pending.text(l).to_owned(),
        None => W::NoResult.text(l).to_owned(),
    };
    col()
        .key("run-view-result")
        .role("group")
        .label(W::Result.text(l))
        .w_full()
        .gap(t.layout.space.xxs)
        .child(typography::meta(t, size, W::Result.text(l)).key("run-view-result-title"))
        .child(
            typography::body(t, size, words)
                .key("run-view-result-body")
                .wrap(),
        )
}

fn log<S: 'static>(
    t: &Tokens,
    model: &RunViewModel,
    text: &str,
    (size, send): (SizeClass, Send<S>),
) -> El {
    let l = model.locale;
    let (label, open) = if model.log_open {
        (W::HideLog, true)
    } else {
        (W::ShowLog, false)
    };
    let toggle = press(
        t,
        ("run-view-log-toggle", label.text(l), ButtonKind::Ghost),
        (false, false),
        size,
        (send, RunViewIntent::ToggleLog),
    );
    let mut part = col()
        .key("run-view-log")
        .role("group")
        .label(W::Log.text(l))
        .w_full()
        .gap(t.layout.space.xxs)
        .child(toggle);
    if open {
        part = part
            .child(typography::caption(t, size, W::LogHint.text(l)).key("run-view-log-hint"))
            .child(
                typography::mono(t, size, text.to_owned())
                    .key("run-view-log-body")
                    .wrap(),
            );
    }
    part
}

pub(super) fn conversation<S: 'static>(
    t: &'static Tokens,
    model: &RunViewModel,
    run: &RunFacts,
    (size, send): (SizeClass, Send<S>),
    session: Option<(&TranscriptState, TranscriptHost<S>)>,
) -> El {
    let l = model.locale;
    let mut part = col()
        .key("run-view-conversation")
        .w_full()
        .gap(t.layout.space.sm);
    if let (RunConversation::Session, Some((state, host))) = (run.conversation, session) {
        return part.child(transcript(t, state, host, size));
    }
    part = part.child(typography::caption(t, size, W::ReadOnly.text(l)).key("run-view-read-only"));
    part = part.child(result(t, model, run, size));
    if let Some(text) = &run.log {
        part = part.child(log(t, model, text, (size, send)));
    }
    part
}
