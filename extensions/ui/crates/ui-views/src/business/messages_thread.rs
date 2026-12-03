//! The open thread: its header, its lines (people, agents, system notes and
//! cards), and below them the composer for a member, the join notice for a
//! reader, and the turn budget of an agents-only conversation.

use systemprompt_ui_components::avatar::Avatar;
use systemprompt_ui_components::button::ButtonKind;
use systemprompt_ui_components::chip::Chip;
use systemprompt_ui_components::empty_state::EmptyState;
use systemprompt_ui_components::layout::Divider;
use systemprompt_ui_components::list_row::ListRow;
use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_components::reference::reference_row;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, ScrollSpec, TextEdit, col, row};
use systemprompt_ui_components::typography;

use super::common::{action, load_state, pressable};
use super::messages_composer::composer;
use super::messages_rail::agent_badge;
use super::strings::{BizWords as W, say, word};
use super::{
    AuthorKind, CardKind, ConversationClass, MessageLine, MessagesHost, MessagesIntent,
    SystemCode, ThreadAccess, ThreadView,
};
use crate::governance::{muted_line, two_line_height};
use crate::transcript::RowRef;

const fn card_word(kind: CardKind) -> W {
    match kind {
        CardKind::Session => W::CardSession,
        CardKind::Document => W::CardDocument,
        CardKind::Approval => W::CardApproval,
    }
}

const fn system_word(code: SystemCode) -> W {
    match code {
        SystemCode::AgentUnavailable => W::SystemAgentUnavailable,
        SystemCode::TurnBudgetSpent => W::SystemTurnBudgetSpent,
    }
}

fn line<S: 'static>(
    t: &Tokens,
    (m, l): (&MessageLine, Locale),
    send: fn(&mut S, MessagesIntent),
    size: SizeClass,
) -> El {
    let key = format!("message-{}", m.id.0);
    let s = &t.layout.space;
    if let Some(code) = m.system.filter(|_| m.author_kind == AuthorKind::System) {
        return muted_line(t, &key, word(l, system_word(code)), size);
    }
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
        muted_line(t, &format!("{key}-deleted"), word(l, W::MessageDeleted), size)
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
    let card = m.card.as_ref().map(|card| {
        let entry = ListRow::new(format!("{key}-card"), card.title.clone())
            .meta(word(l, card_word(card.kind)));
        pressable(entry, size, send, MessagesIntent::OpenCard(card.id.clone())).build(t)
    });
    let refs = if m.deleted {
        None
    } else {
        reference_row(t, (&key, &m.body), size, (send, MessagesIntent::OpenReference))
    };
    let badge = (m.author_kind == AuthorKind::Agent).then(|| agent_badge(t, format!("{key}-agent"), l));
    let mut text = col()
        .grow(1.0)
        .shrink()
        .min_w(s.none)
        .gap(s.xxs)
        .child(
            row()
                .key(format!("{key}-meta"))
                .gap(s.xs)
                .center_y()
                .child(typography::meta(t, size, meta.clone()))
                .children(badge),
        )
        .child(body)
        .children(refs)
        .children(card)
        .child(row().key(format!("{key}-files")).gap(s.xxs).children(files));
    if m.mine {
        text = text
            .px(s.sm)
            .py(s.xs)
            .radius(t.layout.control_radius)
            .fill(t.kit.c.layer_01);
    }
    row()
        .key(key)
        .label(format!("{meta}: {}", m.body))
        .w_full()
        .gap(s.sm)
        .child(Avatar::new(m.author.as_str(), m.author.clone()).build(t))
        .child(text)
}

fn head<S: 'static>(
    t: &Tokens,
    (thread, l): (&ThreadView, Locale),
    send: fn(&mut S, MessagesIntent),
    (size, _): (SizeClass, bool),
) -> El {
    let s = &t.layout.space;
    let mut about = Vec::new();
    if thread.class == ConversationClass::Group {
        about.push(word(l, if thread.public { W::Public } else { W::Private }).to_owned());
    }
    if thread.class == ConversationClass::AgentOnly {
        about.push(word(l, W::AgentOnly).to_owned());
    }
    if !thread.members.is_empty() {
        about.push(thread.members.clone());
    }
    let leave = (thread.access == ThreadAccess::Member
        && matches!(thread.class, ConversationClass::Group | ConversationClass::AgentOnly))
    .then(|| {
        action(
            t,
            ("thread-leave", word(l, W::Leave)),
            (ButtonKind::Ghost, false),
            send,
            MessagesIntent::Leave,
            size,
        )
    });
    let back = Some(action(
        t,
        ("thread-back", word(l, W::BackToConversations)),
        (ButtonKind::Ghost, false),
        send,
        MessagesIntent::CloseThread,
            size,
        ));
    row()
        .key("thread-head")
        .w_full()
        .min_h(two_line_height(t, size))
        .gap(s.sm)
        .center_y()
        .child(
            col()
                .shrink()
                .min_w(s.none)
                .gap(s.xxs)
                .child(
                    typography::item_title(t, size, thread.title.clone())
                        .truncate()
                        .min_w(s.none),
                )
                .child(
                    typography::meta(t, size, about.join(", "))
                        .key("thread-about")
                        .truncate(),
                ),
        )
        .child(row().grow(1.0))
        .children(leave)
        .children(back)
}

fn foot<S: 'static>(
    t: &Tokens,
    (thread, l, id): (&ThreadView, Locale, Option<RowRef>),
    (draft, host): (&TextEdit, MessagesHost<S>),
    size: SizeClass,
) -> Vec<El> {
    let send = host.send;
    let s = &t.layout.space;
    let mut out = Vec::new();
    if thread.thinking {
        out.push(muted_line(
            t,
            "thread-thinking",
            &say(l, W::AgentThinking, &[("name", thread.title.as_str())]),
            size,
        ));
    }
    if let Some(turns) = thread.turns {
        let count = turns.left.to_string();
        let continue_step = turns.spent.then(|| {
            action(
                t,
                ("thread-continue", word(l, W::Continue)),
                (ButtonKind::Secondary, false),
                send,
                MessagesIntent::Continue,
            size,
        )
        });
        out.push(
            row()
                .key("thread-turns")
                .w_full()
                .gap(s.sm)
                .center_y()
                .child(muted_line(
                    t,
                    "thread-turns-left",
                    &say(l, W::TurnsLeft, &[("count", count.as_str())]),
                    size,
                ))
                .children(continue_step),
        );
    }
    if let Some(cause) = thread.failed.as_ref() {
        out.push(muted_line(
            t,
            "thread-failed",
            &say(l, W::ActionFailed, &[("cause", cause.as_str())]),
            size,
        ));
    }
    match thread.access {
        ThreadAccess::Reader => {
            let join = id.map(|id| {
                action(
                    t,
                    ("thread-join", word(l, W::Join)),
                    (ButtonKind::Primary, false),
                    send,
                    MessagesIntent::Join(id),
            size,
        )
            });
            out.push(
                row()
                    .key("thread-reader")
                    .w_full()
                    .gap(s.sm)
                    .center_y()
                    .child(muted_line(t, "thread-reader-notice", word(l, W::ReaderNotice), size))
                    .child(row().grow(1.0))
                    .children(join),
            );
        },
        ThreadAccess::Member => out.push(composer(t, (thread, l), draft, host, size)),
    }
    out
}

pub(super) fn thread_view<S: 'static>(
    t: &Tokens,
    (thread, l, id): (&ThreadView, Locale, Option<RowRef>),
    (draft, host): (&TextEdit, MessagesHost<S>),
    (size, compact): (SizeClass, bool),
) -> El {
    let send = host.send;
    let s = &t.layout.space;
    let state = load_state(
        t,
        ("thread-read", thread.title.as_str()),
        &thread.load,
        (size, l),
        move |s: &mut S| send(s, MessagesIntent::Retry),
    );
    let body = state.unwrap_or_else(|| {
        if thread.messages.is_empty() {
            EmptyState::new("thread-empty", word(l, W::NoMessages)).build(t)
        } else {
            col()
                .key("thread-lines")
                .w_full()
                .gap(s.md)
                .children(thread.messages.iter().map(|m| line(t, (m, l), send, size)))
        }
    });
    let scroller = col()
        .key("thread-body")
        .w_full()
        .grow(1.0)
        .shrink()
        .min_h(s.none)
        .py(s.sm)
        .scroll(ScrollSpec::stick_bottom())
        .scroll_edge_fade(s.lg)
        .child(body);
    col()
        .key("thread")
        .label(thread.title.clone())
        .w_full()
        .grow(1.0)
        .min_h(s.none)
        .gap(s.sm)
        .child(head(t, (thread, l), send, (size, compact)))
        .child(Divider::horizontal().build(t))
        .child(scroller)
        .children(foot(t, (thread, l, id), (draft, host), size))
}
