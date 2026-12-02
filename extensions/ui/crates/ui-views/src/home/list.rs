//! The Home page's sessions by day: each day's label over its rows, the
//! top-level sessions only, in one scrolling list.

use systemprompt_screens::sidebar::{DayBucket, SidebarRow};
use systemprompt_ui_components::locale::Catalogue;
use systemprompt_ui_components::motion;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, ScrollSpec, col, text};
use systemprompt_ui_components::theme::rune_kit::{ScrollBar, ScrollBarStyle};
use systemprompt_ui_components::typography::TextRole;

use super::strings::HomeWords;
use super::{Listing, row};
use crate::frame::{Dispatch, SizeClass};

pub(super) fn list<S: 'static>(
    t: &Tokens,
    rows: &[SidebarRow],
    at: Listing<'_, S>,
    (size, send): (SizeClass, Dispatch<S>),
    layer: &mut Vec<El>,
) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    let locale = at.locale;
    let mut days: Vec<(DayBucket, Vec<El>)> = Vec::new();
    let mut index = 0;
    for entry in rows {
        match entry {
            SidebarRow::Header(day) => days.push((*day, Vec::new())),
            SidebarRow::Session(session) if session.depth == 0 => {
                let drawn = row::session(t, session, at, (size, send), layer);
                let el = motion::staggered(t, drawn, index);
                index += 1;
                match days.last_mut() {
                    Some((_, list)) => list.push(el),
                    None => days.push((DayBucket::Today, vec![el])),
                }
            },
            SidebarRow::Session(_) => {},
        }
    }
    let style = ScrollBarStyle::native(t.colors.scrollbar_thumb, t.colors.scrollbar_thumb_hover);
    col()
        .key("home-session-list")
        .label(HomeWords::Sessions.text(locale))
        .w_full()
        .grow(1.0)
        .shrink()
        .min_h(s.none)
        .scroll(ScrollSpec::default())
        .scroll_edge_fade(s.lg)
        .children(days.into_iter().map(|(day, rows)| {
            let label = crate::frame::strings::day(locale, day);
            col()
                .key(format!("home-day-{day:?}"))
                .w_full()
                .child(
                    text(label)
                        .key("label")
                        .role("heading")
                        .level(3)
                        .label(label)
                        .font(TextRole::Caption.style(t, size))
                        .color(k.c.text_muted)
                        .px(s.xs)
                        .pt(s.sm)
                        .pb(s.xxs),
                )
                .children(rows)
        }))
        .scroll_bar_styled(style)
        .role("listbox")
        .focus_group()
        .pb(s.sm)
}
