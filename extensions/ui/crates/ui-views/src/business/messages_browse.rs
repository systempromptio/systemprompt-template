//! The public groups a member can join, each with its member count and a
//! join step, or joined when they already belong.

use systemprompt_ui_components::button::ButtonKind;
use systemprompt_ui_components::chip::{Chip, ChipTone};
use systemprompt_ui_components::list_row::ListRow;
use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, ScrollSpec, col, row};
use systemprompt_ui_components::typography;

use super::common::{action, load_state, section};
use super::strings::{BizWords as W, say, word};
use super::{BrowseRow, BrowseView, MessagesHost, MessagesIntent};
use crate::governance::two_line_height;

fn group<S: 'static>(
    t: &Tokens,
    (g, l): (&BrowseRow, Locale),
    send: fn(&mut S, MessagesIntent),
    size: SizeClass,
) -> El {
    let key = format!("browse-{}", g.id.0);
    let count = g.members.to_string();
    let trailing = if g.joined {
        Chip::new(format!("{key}-joined"), word(l, W::Joined))
            .tone(ChipTone::Success)
            .build(t)
    } else {
        let join_key = format!("{key}-join");
        action(
            t,
            (join_key.as_str(), word(l, W::Join)),
            (ButtonKind::Secondary, false),
            send,
            MessagesIntent::Join(g.id.clone()),
            size,
        )
    };
    ListRow::new(key, g.name.clone())
        .meta(say(l, W::MemberCount, &[("count", count.as_str())]))
        .trailing(trailing)
        .size_class(size)
        .build(t)
        .min_h(two_line_height(t, size))
}

pub(super) fn browse<S: 'static>(
    t: &Tokens,
    (view, l): (&BrowseView, Locale),
    host: MessagesHost<S>,
    size: SizeClass,
) -> El {
    let send = host.send;
    let s = &t.layout.space;
    let title = word(l, W::BrowseGroups);
    let state = load_state(
        t,
        ("browse-read", title),
        &view.load,
        (size, l),
        move |s: &mut S| send(s, MessagesIntent::Browse),
    );
    let body = state.unwrap_or_else(|| {
        let rows = view
            .groups
            .iter()
            .map(|g| group(t, (g, l), send, size))
            .collect();
        section(
            t,
            ("browse-groups", title),
            rows,
            (size, word(l, W::NoPublicGroups)),
        )
    });
    let head = row()
        .key("browse-head")
        .w_full()
        .gap(s.sm)
        .center_y()
        .child(
            typography::item_title(t, size, title)
                .truncate()
                .shrink()
                .min_w(s.none),
        )
        .child(row().grow(1.0))
        .child(action(
            t,
            ("browse-close", word(l, W::Cancel)),
            (ButtonKind::Ghost, false),
            send,
            MessagesIntent::CloseBrowse,
            size,
        ));
    col()
        .key("browse")
        .label(title)
        .w_full()
        .grow(1.0)
        .min_h(s.none)
        .gap(s.md)
        .child(head)
        .child(
            col()
                .key("browse-body")
                .w_full()
                .grow(1.0)
                .min_h(s.none)
                .scroll(ScrollSpec::default())
                .scroll_edge_fade(s.lg)
                .child(body),
        )
}
