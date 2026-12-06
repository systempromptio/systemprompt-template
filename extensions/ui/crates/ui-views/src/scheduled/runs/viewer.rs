//! One run: its title and state, timing, the question it waits on with the
//! reply field, its conversation and result, the log on demand, and Stop,
//! Run again, Edit task and Open in chat. At Wide the facts stand beside the
//! body.

use systemprompt_ui_components::button::ButtonKind;
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::notice::InlineNotice;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, LiveRegion, TextEdit, col, row};
use systemprompt_ui_components::typography;

use super::frame::{RunPage, RunPagePresses, framed, press};
use super::look::{spoken, state_chip, timing};
use super::viewer_parts::{conversation, question, reply};
use super::words::RunViewWords as W;
use super::{RunAction, RunFacts, RunViewIntent, RunViewModel};
use crate::transcript::{TranscriptHost, TranscriptState};

pub const RUN_VIEW_KEY: &str = "run-view";

/// What the viewer borrows from its host each frame: the reply field, where
/// presses go, and the run's session when the transcript views draw it.
#[derive(Debug)]
pub struct RunViewHost<'a, S> {
    pub reply: &'a TextEdit,
    pub reply_lens: fn(&mut S) -> &mut TextEdit,
    pub send: fn(&mut S, RunViewIntent),
    pub transcript: Option<(&'a TranscriptState, TranscriptHost<S>)>,
}

fn actions<S: 'static>(
    t: &Tokens,
    model: &RunViewModel,
    run: &RunFacts,
    (size, send): (SizeClass, fn(&mut S, RunViewIntent)),
) -> El {
    let l = model.locale;
    let busy = model.busy;
    let mut line = row()
        .key("run-view-actions")
        .w_full()
        .gap(t.layout.space.xs)
        .flex_wrap()
        .justify_end();
    if run.row.state.is_live() && run.can_cancel {
        let stopping = busy == Some(RunAction::Cancel);
        let label = if stopping { W::Stopping } else { W::Stop };
        line = line.child(press(
            t,
            ("run-view-stop", label.text(l), ButtonKind::Danger),
            (busy.is_some(), stopping),
            size,
            (send, RunViewIntent::Cancel),
        ));
    }
    if run.can_rerun && !run.row.state.is_live() {
        let again = busy == Some(RunAction::Rerun);
        let label = if again { W::Rerunning } else { W::Rerun };
        line = line.child(press(
            t,
            ("run-view-rerun", label.text(l), ButtonKind::Secondary),
            (busy.is_some(), again),
            size,
            (send, RunViewIntent::Rerun),
        ));
    }
    line = line.child(press(
        t,
        ("run-view-edit", W::Edit.text(l), ButtonKind::Ghost),
        (busy.is_some(), false),
        size,
        (send, RunViewIntent::Edit),
    ));
    if run.conversation == super::RunConversation::Chat {
        line = line.child(press(
            t,
            ("run-view-chat", W::OpenChat.text(l), ButtonKind::Ghost),
            (false, false),
            size,
            (send, RunViewIntent::OpenChat),
        ));
    }
    line
}

fn facts(t: &Tokens, run: &RunFacts, size: SizeClass, l: Locale) -> El {
    let mut lines = vec![
        typography::meta(t, size, timing(&run.row, l))
            .key("run-view-timing")
            .wrap(),
    ];
    if let Some(turns) = run.turns {
        let said = W::Turns.say(l, &[("turns", &turns.to_string())]);
        lines.push(typography::meta(t, size, said).key("run-view-turns"));
    }
    if let Some(cost) = &run.cost {
        let said = W::Cost.say(l, &[("cost", cost.as_str())]);
        lines.push(typography::meta(t, size, said).key("run-view-cost"));
    }
    col()
        .key("run-view-facts")
        .role("group")
        .label(W::Facts.text(l))
        .gap(t.layout.space.xxs)
        .children(lines)
}

fn head(t: &Tokens, run: &RunFacts, size: SizeClass, l: Locale) -> El {
    row()
        .key("run-view-head")
        .role("group")
        .label(spoken(&run.row, l))
        .w_full()
        .gap(t.layout.space.sm)
        .center_y()
        .flex_wrap()
        .child(
            typography::item_title(t, size, run.row.title.clone())
                .key("run-view-title")
                .wrap()
                .grow(1.0),
        )
        .child(
            state_chip(t, "run-view-state", run.row.state, size, l).live_region(LiveRegion::Polite),
        )
}

fn body<S: 'static>(
    t: &'static Tokens,
    model: &RunViewModel,
    run: &RunFacts,
    host: &RunViewHost<'_, S>,
    size: SizeClass,
) -> Vec<El> {
    let l = model.locale;
    let mut main = vec![head(t, run, size, l)];
    if size != SizeClass::Wide {
        main.push(facts(t, run, size, l));
    }
    if let Some(fault) = &model.fault {
        let said = W::ActionFailed.say(l, &[("reason", fault.as_str())]);
        main.push(
            InlineNotice::new("run-view-fault", said)
                .size_class(size)
                .build(t)
                .live_region(LiveRegion::Assertive),
        );
    }
    if let Some(asked) = &run.question {
        main.push(question(t, model, asked, (size, host.send)));
    }
    main.push(actions(t, model, run, (size, host.send)));
    main.push(conversation(
        t,
        model,
        run,
        (size, host.send),
        host.transcript,
    ));
    if run.can_reply && run.question.is_none() {
        main.push(reply(
            t,
            model,
            (host.reply, host.reply_lens, host.send),
            size,
        ));
    }
    if size == SizeClass::Wide {
        let s = &t.layout.space;
        let aside = col()
            .key("run-view-side")
            .gap(s.sm)
            .child(facts(t, run, size, l));
        let left = col()
            .key("run-view-main")
            .grow(1.0)
            .gap(s.md)
            .children(main);
        return vec![
            row()
                .key("run-view-columns")
                .w_full()
                .gap(s.lg)
                .child(left)
                .child(aside),
        ];
    }
    main
}

#[must_use]
pub fn run_viewer<S: 'static>(
    t: &'static Tokens,
    model: &RunViewModel,
    host: &RunViewHost<'_, S>,
    size: SizeClass,
) -> El {
    let l = model.locale;
    let send = host.send;
    let back = press(
        t,
        ("run-view-back", W::Back.text(l), ButtonKind::Ghost),
        (false, false),
        size,
        (send, RunViewIntent::Back),
    );
    let page = RunPage {
        key: RUN_VIEW_KEY,
        title: W::Conversation.text(l).to_owned(),
        failed: W::ViewFailed,
        empty: W::Gone.text(l).to_owned(),
        locale: l,
    };
    let page = RunPage {
        title: model
            .run
            .as_ref()
            .and_then(|r| r.row.routine.clone())
            .unwrap_or(page.title),
        ..page
    };
    let rows = model
        .run
        .as_ref()
        .map(|run| body(t, model, run, host, size))
        .unwrap_or_default();
    let presses = RunPagePresses {
        send,
        retry: RunViewIntent::Retry,
        ask: RunViewIntent::AskAccess,
        trailing: Some(back),
    };
    framed(t, &page, (&model.load, size), presses, rows)
}
