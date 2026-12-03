//! The open thread: its header with the conversation's mode, its lines drawn
//! for the kind of sender that wrote them, and the composer below. A person
//! to person line is plain, an agent's line for a person carries the agent's
//! badge, and an agents-only thread is drawn as a quiet machine thread.

use systemprompt_ui_components::button::ButtonKind;
use systemprompt_ui_components::chip::Chip;
use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, TextEdit, col, row};
use systemprompt_ui_components::typography;

use super::common::{action, load_state};
use super::messages_composer::composer;
use super::messages_kinds::{agent_line, machine_thread, mode_chip};
use super::strings::{BizWords as W, say, word};
use super::{AuthorKind, ConversationMode, MessageLine, MessagesHost, MessagesIntent, ThreadView};
use crate::governance::muted_line;

fn person_line(t: &Tokens, (m, l): (&MessageLine, Locale), size: SizeClass) -> El {
    let key = format!("message-{}", m.id.0);
    let author = if m.mine {
        word(l, W::You).to_owned()
    } else {
        m.author.clone()
    };
    let mut meta = format!("{author}, {}", m.when);
    if m.edited {
        meta = format!("{meta}, {}", word(l, W::Edited));
    }
    let body = if m.deleted {
        muted_line(
            t,
            &format!("{key}-deleted"),
            word(l, W::MessageDeleted),
            size,
        )
    } else {
        typography::body(t, size, m.body.clone()).wrap()
    };
    let files = m.attachments.iter().enumerate().map(|(i, name)| {
        Chip::new(
            format!("{key}-file-{i}"),
            say(l, W::Attachment, &[("name", name.as_str())]),
        )
        .build(t)
    });
    col()
        .key(key.clone())
        .label(format!("{meta}: {}", m.body))
        .w_full()
        .gap(t.layout.space.xxs)
        .child(typography::meta(t, size, meta))
        .child(body)
        .child(
            row()
                .key(format!("{key}-files"))
                .gap(t.layout.space.xxs)
                .children(files),
        )
}

fn line(t: &Tokens, (m, l): (&MessageLine, Locale), size: SizeClass) -> El {
    match m.author_kind {
        AuthorKind::Agent => agent_line(t, (m, l), size),
        AuthorKind::Person => person_line(t, (m, l), size),
    }
}

fn conversation_lines<S: 'static>(
    t: &Tokens,
    (thread, l): (&ThreadView, Locale),
    send: fn(&mut S, MessagesIntent),
    size: SizeClass,
) -> El {
    if thread.mode == ConversationMode::A2a {
        return machine_thread(t, (thread, l), send, size);
    }
    col()
        .key("thread-lines")
        .w_full()
        .gap(t.layout.space.sm)
        .children(thread.messages.iter().map(|m| line(t, (m, l), size)))
}

pub(super) fn thread_view<S: 'static>(
    t: &Tokens,
    (thread, l): (&ThreadView, Locale),
    draft: &TextEdit,
    host: MessagesHost<S>,
    size: SizeClass,
) -> El {
    let send = host.send;
    let state = load_state(
        t,
        ("thread-read", thread.title.as_str()),
        &thread.load,
        (size, l),
        move |s: &mut S| {
            send(s, MessagesIntent::Retry);
        },
    );
    let body = state.unwrap_or_else(|| {
        if thread.messages.is_empty() {
            muted_line(t, "thread-empty", word(l, W::NoMessages), size)
        } else {
            conversation_lines(t, (thread, l), send, size)
        }
    });
    let failed = thread.failed.as_ref().map(|cause| {
        muted_line(
            t,
            "thread-failed",
            &say(l, W::ActionFailed, &[("cause", cause.as_str())]),
            size,
        )
    });
    col()
        .key("thread")
        .label(thread.title.clone())
        .w_full()
        .gap(t.layout.space.sm)
        .child(action(
            t,
            ("thread-back", word(l, W::BackToConversations)),
            (ButtonKind::Ghost, false),
            send,
            MessagesIntent::CloseThread,
            size,
        ))
        .child(
            row()
                .key("thread-head")
                .w_full()
                .gap(t.layout.space.xs)
                .center_y()
                .child(
                    typography::section_title(t, size, thread.title.clone())
                        .truncate()
                        .shrink(),
                )
                .child(mode_chip(t, "thread-mode".to_owned(), thread.mode, l)),
        )
        .child(body)
        .children(failed)
        .child(composer(t, (thread, l), draft, host, size))
}
