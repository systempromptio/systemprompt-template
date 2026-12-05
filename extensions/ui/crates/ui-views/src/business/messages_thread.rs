//! The open thread: its header, its lines (people, agents, system notes and
//! cards), and below them the composer for a member, the join notice for a
//! reader, and the turn budget of an agents-only conversation.

use systemprompt_ui_components::button::ButtonKind;
use systemprompt_ui_components::empty_state::EmptyState;
use systemprompt_ui_components::layout::Divider;
use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, ScrollSpec, TextEdit, col, row};
use systemprompt_ui_components::typography;

use super::common::{action, load_state};
use super::messages_foot::foot;
use super::messages_lines::lines;
use super::strings::{BizWords as W, say, word};
use super::{
    ConversationClass, MessageProblem, MessagesHost, MessagesIntent, ThreadProblem, ThreadView,
};
use crate::governance::{muted_line, two_line_height};

pub(super) const fn problem_word(problem: MessageProblem) -> W {
    match problem {
        MessageProblem::NotAMember => W::ErrNotAMember,
        MessageProblem::NotAChannel => W::ErrNotAChannel,
        MessageProblem::ChannelExists => W::ErrChannelExists,
        MessageProblem::UnknownMember => W::ErrUnknownMember,
        MessageProblem::UnknownAgent => W::ErrUnknownAgent,
        MessageProblem::Invalid => W::ErrInvalid,
        MessageProblem::Forbidden => W::ErrForbidden,
        MessageProblem::NotFound => W::ErrNotFound,
        MessageProblem::NotAuthor => W::ErrNotAuthor,
        MessageProblem::NotCreator => W::ErrNotCreator,
        MessageProblem::ShareRefused => W::ErrShareRefused,
        MessageProblem::NoAccount => W::ErrNoAccount,
        MessageProblem::Unreachable => W::ErrUnreachable,
        MessageProblem::NotServed => W::ErrNotServed,
        MessageProblem::Generic => W::ErrGeneric,
    }
}

#[expect(
    clippy::too_many_lines,
    reason = "one element tree or match, read top to bottom"
)]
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
    let leave: Vec<El> = if !thread.can_leave {
        Vec::new()
    } else if thread.confirm_leave {
        vec![
            muted_line(
                t,
                "thread-leave-ask",
                &say(l, W::LeaveConfirm, &[("name", thread.title.as_str())]),
                size,
            ),
            action(
                t,
                ("thread-leave-confirm", word(l, W::Leave)),
                (ButtonKind::Primary, false),
                send,
                MessagesIntent::Leave,
                size,
            ),
            action(
                t,
                ("thread-leave-cancel", word(l, W::Cancel)),
                (ButtonKind::Ghost, false),
                send,
                MessagesIntent::CancelLeave,
                size,
            ),
        ]
    } else {
        vec![action(
            t,
            ("thread-leave", word(l, W::Leave)),
            (ButtonKind::Ghost, false),
            send,
            MessagesIntent::Leave,
            size,
        )]
    };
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

fn missing<S: 'static>(
    t: &Tokens,
    (problem, l): (ThreadProblem, Locale),
    send: fn(&mut S, MessagesIntent),
    size: SizeClass,
) -> El {
    let words = match problem {
        ThreadProblem::NotFound => W::ThreadNotFound,
        ThreadProblem::Forbidden => W::ThreadForbidden,
    };
    col()
        .key("thread-missing")
        .w_full()
        .gap(t.layout.space.sm)
        .child(muted_line(t, "thread-missing-why", word(l, words), size))
        .child(action(
            t,
            ("thread-missing-back", word(l, W::BackToConversations)),
            (ButtonKind::Secondary, false),
            send,
            MessagesIntent::CloseThread,
            size,
        ))
}

pub(super) fn thread_view<S: 'static>(
    t: &Tokens,
    (thread, l): (&ThreadView, Locale),
    (draft, host): (&TextEdit, MessagesHost<S>),
    (size, compact): (SizeClass, bool),
) -> El {
    let send = host.send;
    let s = &t.layout.space;
    let load = if thread.known || thread.problem.is_some() {
        thread.load.clone()
    } else {
        crate::governance::PageLoad::Loading
    };
    let state = thread.problem.map_or_else(
        || {
            load_state(
                t,
                ("thread-read", thread.title.as_str()),
                &load,
                (size, l),
                move |s: &mut S| send(s, MessagesIntent::Retry),
            )
        },
        |problem| Some(missing(t, (problem, l), send, size)),
    );
    let body = state.unwrap_or_else(|| {
        if thread.messages.is_empty() {
            EmptyState::new("thread-empty", word(l, W::NoMessages)).build(t)
        } else {
            lines(t, (thread, l), send, size)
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
        .children(foot(t, (thread, l), (draft, host), size))
}
