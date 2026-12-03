//! The Messages destination: a rail of the team's groups, direct messages and
//! agent conversations with the people and agents directory, beside the open
//! thread, the public groups to browse or the new-group form. Compact, or in
//! the pane, it shows one of them at a time.

use systemprompt_ui_components::button::ButtonKind;
use systemprompt_ui_components::empty_state::EmptyState;
use systemprompt_ui_components::layout::Divider;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, ScrollSpec, col, row};
use systemprompt_ui_components::typography;

use super::common::{Flow, PageFrame, action, page};
use super::messages_browse::browse;
use super::messages_new::new_group;
use super::messages_rail::rail;
use super::messages_thread::thread_view;
use super::strings::{BizWords as W, say, word};
use super::{MessagesEdits, MessagesHost, MessagesIntent, MessagesModel};
use crate::frame::work::Place;
use crate::governance::muted_line;

fn none_open<S: 'static>(
    t: &Tokens,
    model: &MessagesModel,
    send: fn(&mut S, MessagesIntent),
    size: SizeClass,
) -> El {
    let l = model.locale;
    let s = &t.layout.space;
    col()
        .key("thread-none-hint")
        .w_full()
        .grow(1.0)
        .center()
        .gap(s.sm)
        .child(EmptyState::new("thread-none", word(l, W::PickConversation)).build(t))
        .child(muted_line(t, "thread-none-how", word(l, W::PaneHint), size))
        .child(
            row()
                .key("thread-none-steps")
                .gap(s.xs)
                .child(action(
                    t,
                    ("thread-none-new-group", word(l, W::NewGroup)),
                    (ButtonKind::Secondary, false),
                    send,
                    MessagesIntent::NewGroup,
                    size,
                ))
                .child(action(
                    t,
                    ("thread-none-browse", word(l, W::BrowseGroups)),
                    (ButtonKind::Ghost, false),
                    send,
                    MessagesIntent::Browse,
                    size,
                )),
        )
}

fn detail<S: 'static>(
    t: &Tokens,
    model: &MessagesModel,
    (edits, host): (MessagesEdits<'_>, MessagesHost<S>),
    (size, compact): (SizeClass, bool),
) -> Option<El> {
    let l = model.locale;
    if let Some(form) = &model.compose {
        return Some(new_group(
            t,
            (form, l),
            ((edits.name, edits.opening), host),
            size,
        ));
    }
    if let Some(view) = &model.browse {
        return Some(browse(t, (view, l), host, size));
    }
    model
        .thread
        .as_ref()
        .map(|thread| thread_view(t, (thread, l), (edits.draft, host), (size, compact)))
}

pub fn messages_page<S: 'static>(
    t: &Tokens,
    model: &MessagesModel,
    edits: MessagesEdits<'_>,
    host: MessagesHost<S>,
    size: SizeClass,
) -> El {
    let l = model.locale;
    let send = host.send;
    let s = &t.layout.space;
    let wide = model.place == Place::Centre && !size.is_compact();
    let (flow, body) = if wide {
        let open = detail(t, model, (edits, host), (size, false))
            .unwrap_or_else(|| none_open(t, model, send, size));
        let side = t.layout.sidebar_width;
        let wide_body = row()
            .key("messages-wide")
            .w_full()
            .grow(1.0)
            .min_h(s.none)
            .gap(s.md)
            .child(
                col()
                    .key("messages-leading")
                    .w(side)
                    .min_w(side)
                    .h_full()
                    .min_h(s.none)
                    .scroll(ScrollSpec::default())
                    .scroll_edge_fade(s.lg)
                    .child(rail(t, model, (edits.search, host), size)),
            )
            .child(Divider::vertical().build(t))
            .child(
                col()
                    .key("messages-trailing")
                    .grow(1.0)
                    .shrink()
                    .min_w(s.none)
                    .h_full()
                    .min_h(s.none)
                    .child(open),
            );
        (Flow::Fill, wide_body)
    } else {
        detail(t, model, (edits, host), (size, true)).map_or_else(
            || (Flow::Scroll, rail(t, model, (edits.search, host), size)),
            |open| (Flow::Fill, open),
        )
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
        flow,
    };
    page(t, &frame, trailing, vec![body])
}
