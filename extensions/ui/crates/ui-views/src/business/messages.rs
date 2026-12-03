//! The Messages destination: the team's conversations, each with its mode
//! (person to person, agent and person, agents only) and unread count,
//! beside the open thread with its composer, which can carry the Drive
//! document open in the working pane as an attachment.

use systemprompt_ui_components::button::ButtonKind;
use systemprompt_ui_components::chip::{Chip, ChipTone};
use systemprompt_ui_components::list_row::ListRow;
use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, TextEdit, col, row};
use systemprompt_ui_components::typography;

use super::common::{PageFrame, action, load_state, page, pressable, section};
use super::messages_kinds::mode_chip;
use super::messages_thread::thread_view;
use super::strings::{BizWords as W, say, word};
use super::{ConversationRow, MessagesHost, MessagesIntent, MessagesModel};
use crate::frame::work::Place;
use crate::governance::{muted_line, two_line_height};

fn conversation_row<S: 'static>(
    t: &Tokens,
    (c, l): (&ConversationRow, Locale),
    send: fn(&mut S, MessagesIntent),
    size: SizeClass,
) -> El {
    let key = format!("conversation-{}", c.id.0);
    let mut cues = vec![mode_chip(
        t,
        format!("conversation-mode-{}", c.id.0),
        c.mode,
        l,
    )];
    let mut entry = ListRow::new(key, c.title.clone()).selected(c.selected);
    if c.unread > 0 {
        let count = c.unread.to_string();
        entry = entry.meta(say(l, W::Unread, &[("count", count.as_str())]));
        cues.push(
            Chip::new(
                format!("conversation-unread-{}", c.id.0),
                word(l, W::Messages),
            )
            .count(c.unread)
            .tone(ChipTone::AccentSubtle)
            .build(t),
        );
    }
    let entry = entry.trailing(
        row()
            .key(format!("conversation-cues-{}", c.id.0))
            .gap(t.layout.space.xxs)
            .center_y()
            .children(cues),
    );
    pressable(entry, size, send, MessagesIntent::Open(c.id.clone()))
        .build(t)
        .min_h(two_line_height(t, size))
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
        .map(|c| conversation_row(t, (c, l), send, size))
        .collect();
    state.unwrap_or_else(|| {
        section(
            t,
            ("conversations", word(l, W::Conversations)),
            rows,
            (size, word(l, W::NoConversations)),
        )
    })
}

fn wide_body<S: 'static>(
    t: &Tokens,
    model: &MessagesModel,
    (draft, host): (&TextEdit, MessagesHost<S>),
    size: SizeClass,
) -> El {
    let l = model.locale;
    let s = &t.layout.space;
    let open = model.thread.as_ref().map_or_else(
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
    let send = host.send;
    let wide = model.place == Place::Centre && !size.is_compact();
    let body = match &model.thread {
        _ if wide => wide_body(t, model, (draft, host), size),
        Some(thread) => thread_view(t, (thread, l), draft, host, size),
        None => conversations(t, model, host, size),
    };
    let total = model.unread.to_string();
    let trailing = vec![
        typography::meta(t, size, say(l, W::Unread, &[("count", total.as_str())]))
            .key("messages-unread"),
        action(
            t,
            ("messages-refresh", word(l, W::Refresh)),
            (ButtonKind::Ghost, false),
            send,
            MessagesIntent::Refresh,
            size,
        ),
    ];
    let frame = PageFrame {
        key: "messages-page",
        title: word(l, W::Messages),
        place: model.place,
        size,
    };
    page(t, &frame, trailing, vec![body])
}
