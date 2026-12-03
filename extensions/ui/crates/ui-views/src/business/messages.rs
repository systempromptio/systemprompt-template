//! The Messages destination: the team's conversations with their unread
//! counts, and the open thread with its composer, which can carry the Drive
//! document open in the working pane as an attachment.

use systemprompt_ui_components::button::ButtonKind;
use systemprompt_ui_components::chip::{Chip, ChipTone};
use systemprompt_ui_components::list_row::ListRow;
use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::text_field::{AreaDraft, TextAreaProps};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, TextEdit, col, row};
use systemprompt_ui_components::typography;

use super::common::{action, load_state, pressable, section};
use super::strings::{BizWords as W, say, word};
use super::{MessageLine, MessagesHost, MessagesIntent, MessagesModel, ThreadView};
use crate::frame::work::Place;
use crate::governance::muted_line;

fn line(t: &Tokens, (m, l): (&MessageLine, Locale), size: SizeClass) -> El {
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

fn composer<S: 'static>(
    t: &Tokens,
    (thread, l): (&ThreadView, Locale),
    draft: &TextEdit,
    host: MessagesHost<S>,
) -> El {
    let send = host.send;
    let chips = thread.attachments.iter().map(|a| {
        let id = a.id.clone();
        Chip::new(
            format!("message-attach-{}", a.id.0),
            say(l, W::RemoveAttachment, &[("name", a.name.as_str())]),
        )
        .tone(ChipTone::AccentSubtle)
        .on_press(move |s: &mut S| send(s, MessagesIntent::RemoveAttachment(id.clone())))
        .build(t)
    });
    let area = TextAreaProps::new("message-draft", word(l, W::ComposerLabel))
        .grow(2, 8)
        .view_with::<S, _>(t, &t.kit, AreaDraft::new::<S>(draft, host.draft), |area| {
            area
        });
    let mut steps = Vec::new();
    if thread.can_attach {
        steps.push(action(
            t,
            ("message-attach-open", word(l, W::AttachOpen)),
            (ButtonKind::Ghost, thread.sending),
            send,
            MessagesIntent::AttachOpenDocument,
        ));
    }
    let label = if thread.sending {
        word(l, W::Sending)
    } else {
        word(l, W::Send)
    };
    steps.push(action(
        t,
        ("message-send", label),
        (ButtonKind::Primary, thread.sending),
        send,
        MessagesIntent::Send,
    ));
    col()
        .key("message-composer")
        .role("form")
        .label(word(l, W::ComposerLabel))
        .w_full()
        .gap(t.layout.space.xs)
        .child(
            row()
                .key("message-attachments")
                .gap(t.layout.space.xxs)
                .children(chips),
        )
        .child(area)
        .child(
            row()
                .key("message-steps")
                .gap(t.layout.space.xs)
                .children(steps),
        )
}

fn thread_view<S: 'static>(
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
    let lines: Vec<El> = thread
        .messages
        .iter()
        .map(|m| line(t, (m, l), size))
        .collect();
    let body = state.unwrap_or_else(|| {
        if lines.is_empty() {
            muted_line(t, "thread-empty", word(l, W::NoMessages), size)
        } else {
            col()
                .key("thread-lines")
                .w_full()
                .gap(t.layout.space.sm)
                .children(lines)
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
        ))
        .child(typography::section_title(t, size, thread.title.clone()))
        .child(body)
        .children(failed)
        .child(composer(t, (thread, l), draft, host))
}

// Why: in the centre the conversations and the open thread stand side by
// side; in the pane and at Compact the thread takes the list's place.
pub fn messages_page<S: 'static>(
    t: &Tokens,
    model: &MessagesModel,
    draft: &TextEdit,
    host: MessagesHost<S>,
    size: SizeClass,
) -> El {
    let l = model.locale;
    let wide = model.place == Place::Centre && !size.is_compact();
    match &model.thread {
        Some(thread) if !wide => thread_view(t, (thread, l), draft, host, size),
        None if !wide => conversations(t, model, host, size),
        thread => {
            let s = &t.layout.space;
            let open = thread.as_ref().map_or_else(
                || muted_line(t, "thread-none", word(l, W::NoMessages), size),
                |thread| thread_view(t, (thread, l), draft, host, size),
            );
            row()
                .key("messages-wide")
                .w_full()
                .gap(s.lg)
                .child(
                    col()
                        .key("messages-leading")
                        .grow(1.0)
                        .shrink()
                        .min_w(s.none)
                        .child(conversations(t, model, host, size)),
                )
                .child(
                    col()
                        .key("messages-trailing")
                        .grow(2.0)
                        .shrink()
                        .min_w(s.none)
                        .child(open),
                )
        },
    }
}

fn conversations<S: 'static>(
    t: &Tokens,
    model: &MessagesModel,
    host: MessagesHost<S>,
    size: SizeClass,
) -> El {
    let l = model.locale;
    let send = host.send;
    let state = load_state(
        t,
        ("messages-read", word(l, W::Messages)),
        &model.load,
        (size, l),
        move |s: &mut S| {
            send(s, MessagesIntent::Retry);
        },
    );
    let rows = model
        .conversations
        .iter()
        .map(|c| {
            let mut entry = ListRow::new(format!("conversation-{}", c.id.0), c.title.clone())
                .selected(c.selected);
            if c.unread > 0 {
                let count = c.unread.to_string();
                entry = entry.meta(say(l, W::Unread, &[("count", count.as_str())]));
                entry = entry.trailing(
                    Chip::new(
                        format!("conversation-unread-{}", c.id.0),
                        word(l, W::Messages),
                    )
                    .count(c.unread)
                    .tone(ChipTone::AccentSubtle)
                    .build(t),
                );
            }
            pressable(entry, size, send, MessagesIntent::Open(c.id.clone())).build(t)
        })
        .collect();
    let body = state.unwrap_or_else(|| {
        section(
            t,
            ("conversations", word(l, W::Conversations)),
            rows,
            (size, word(l, W::NoConversations)),
        )
    });
    let total = model.unread.to_string();
    col()
        .key("messages-page")
        .w_full()
        .gap(t.layout.space.sm)
        .child(
            row()
                .key("messages-head")
                .w_full()
                .gap(t.layout.space.xs)
                .child(
                    typography::meta(t, size, say(l, W::Unread, &[("count", total.as_str())]))
                        .key("messages-unread"),
                )
                .child(action(
                    t,
                    ("messages-refresh", word(l, W::Refresh)),
                    (ButtonKind::Ghost, false),
                    send,
                    MessagesIntent::Refresh,
                )),
        )
        .child(body)
}
