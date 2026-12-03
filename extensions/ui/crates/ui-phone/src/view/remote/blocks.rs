//! What one turn shows, in the groups of the Dynwork phone model: prose,
//! reasoning folded with how long it took, a run of tool calls folded into
//! one line, the questions and permissions it raised, errors.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::markdown::Markdown;
use systemprompt_ui_components::notice::InlineNotice;
use systemprompt_ui_components::theme::rune::{El, col};
use systemprompt_ui_components::theme::rune_kit::Markdown as KitMarkdown;
use systemprompt_ui_components::typography::{TextRole, mono, role};

use super::super::{Ctx, control, touch};
use super::frame::{press, say, status, word};
use super::model::{RemoteBlock, RemoteTool, RemoteToolStatus};
use super::words::PhoneRemoteWords as W;
use crate::state::remote::{PhoneRemoteHost, PhoneRemoteState};

fn fold<S: PhoneRemoteHost>(
    c: &Ctx<'_>,
    key: &str,
    words: String,
    body: Vec<El>,
    open: bool,
) -> El {
    let toggle = key.to_owned();
    let mut el = col()
        .key(key.to_owned())
        .w_full()
        .gap(c.t.layout.space.xs)
        .child(touch(
            ButtonProps::new(format!("{key}-toggle"), words)
                .size(control(c.size))
                .kind(ButtonKind::Ghost)
                .view(c.t, press::<S>(move |r| r.toggle_open(toggle.clone()))),
            c,
        ));
    if open {
        el = el.children(body);
    }
    el
}

fn tool_line(c: &Ctx<'_>, r: &PhoneRemoteState, key: String, tool: &RemoteTool) -> El {
    let state = word(
        r,
        match tool.status {
            RemoteToolStatus::Running => W::ToolRunning,
            RemoteToolStatus::Done => W::ToolDone,
            RemoteToolStatus::Error => W::ToolError,
        },
    );
    let line = say(
        r,
        W::ToolLine,
        &[
            ("name", &tool.name),
            ("label", &tool.label),
            ("status", state),
        ],
    );
    mono(c.t, c.size, line.clone())
        .key(key)
        .label(line)
        .wrap()
        .w_full()
}

fn tools_words(r: &PhoneRemoteState, count: usize, running: u32, failed: u32) -> String {
    let count = count.to_string();
    if running > 0 {
        say(
            r,
            W::ToolsRunning,
            &[("count", &count), ("running", &running.to_string())],
        )
    } else if failed > 0 {
        say(
            r,
            W::ToolsFailed,
            &[("count", &count), ("failed", &failed.to_string())],
        )
    } else {
        say(r, W::Tools, &[("count", &count)])
    }
}

fn reasoning<S: PhoneRemoteHost>(
    c: &Ctx<'_>,
    r: &PhoneRemoteState,
    key: &str,
    (text, running, seconds): (&str, bool, Option<u32>),
) -> El {
    let words = if running {
        word(r, W::Thinking).to_owned()
    } else {
        seconds.map_or_else(
            || word(r, W::ThoughtPlain).to_owned(),
            |s| say(r, W::Thought, &[("seconds", &s.to_string())]),
        )
    };
    let body = role(c.t, c.size, TextRole::Body, text.to_owned())
        .key(format!("{key}-text"))
        .color(c.t.phone.text_secondary)
        .wrap()
        .w_full();
    let open = r.is_open(key);
    fold::<S>(c, key, words, vec![body], open).busy(running)
}

pub(super) fn block<S: PhoneRemoteHost>(
    c: &Ctx<'_>,
    r: &PhoneRemoteState,
    key: String,
    block: &RemoteBlock,
) -> El {
    match block {
        RemoteBlock::Text { text, streaming } => KitMarkdown::new(text.clone())
            .style(Markdown::style(c.t))
            .streaming(*streaming)
            .selectable(true)
            .build(&c.t.kit)
            .key(key)
            .busy(*streaming)
            .w_full(),
        RemoteBlock::Reasoning {
            text,
            running,
            seconds,
        } => reasoning::<S>(c, r, &key, (text, *running, *seconds)),
        RemoteBlock::Tools {
            tools,
            running,
            failed,
        } => {
            let words = tools_words(r, tools.len(), *running, *failed);
            let lines = tools
                .iter()
                .enumerate()
                .map(|(i, t)| tool_line(c, r, format!("{key}-tool-{i}"), t))
                .collect();
            let open = r.is_open(&key);
            fold::<S>(c, &key, words, lines, open).busy(*running > 0)
        },
        RemoteBlock::Question(q) => {
            let asked = q.items.first().map_or("", |i| i.question.as_str());
            let state = word(r, if q.pending { W::NeedsYou } else { W::Answered });
            status(
                c,
                &key,
                format!("{}: {asked} ({state})", word(r, W::Question)),
                false,
            )
        },
        RemoteBlock::Permission(p) => status(
            c,
            &key,
            say(r, W::Permission, &[("action", &p.action)]),
            false,
        ),
        RemoteBlock::Error(message) => InlineNotice::new(key, message.clone())
            .size_class(c.size)
            .build(c.t),
        RemoteBlock::Other(label) => {
            status(c, &key, say(r, W::Unknown, &[("label", label)]), false)
        },
    }
}
