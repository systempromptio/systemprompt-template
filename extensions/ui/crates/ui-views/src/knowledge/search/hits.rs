//! One result drawn: the title and the passage with the marked words on the
//! kit's snippet, where it sits, and the keys that walk the results.

use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::snippet::Snippet;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, Key, KeyEvent, Tx, col};
use systemprompt_ui_components::typography;

use super::model::{DocHit, DocSearch};
use super::{DocSearchIntent, SearchSend};
use crate::governance::touch_height;
use crate::knowledge::strings::{KnowledgeWords as W, two};

#[must_use]
pub fn hit_key(index: usize) -> String {
    format!("doc-search-hit-{index}")
}

pub(super) fn hit<S: 'static>(
    t: &Tokens,
    (index, hit, focused): (usize, &DocHit, bool),
    (l, size): (Locale, SizeClass),
    send: SearchSend<S>,
) -> El {
    let s = &t.layout.space;
    let id = hit.document.clone();
    let marked = hit.snippet.marked();
    let mut place = vec![hit.space.as_str()];
    place.extend(hit.heading_path.iter().map(String::as_str));
    col()
        .key(hit_key(index))
        .role("listitem")
        .label(two(
            W::ResultIn,
            l,
            [("title", &hit.title), ("space", &hit.space)],
        ))
        .description(hit.snippet.shown())
        .focusable(true)
        .focus_selected(focused)
        .w_full()
        .padding(s.sm)
        .gap(s.xxs)
        .radius(t.layout.control_radius)
        .min_h(touch_height(t, size))
        .on_press(move |st: &mut S| send(st, DocSearchIntent::Open(id.clone())))
        .child(
            Snippet::new(
                format!("{}-title", hit_key(index)),
                hit.title.clone(),
                marked.clone(),
            )
            .locale(l)
            .size_class(size)
            .build(t)
            .a11y_hidden(),
        )
        .child(
            typography::meta(t, size, place.join(" / "))
                .truncate()
                .a11y_hidden(),
        )
        .child(
            Snippet::new(
                format!("{}-snippet", hit_key(index)),
                hit.snippet.shown(),
                marked,
            )
            .locale(l)
            .size_class(size)
            .build(t)
            .a11y_hidden(),
        )
}

pub(super) fn keys<S: 'static>(
    page: &DocSearch,
    send: SearchSend<S>,
) -> impl Fn(&mut S, &KeyEvent, &mut Tx) -> bool + 'static {
    let open = page
        .focus
        .and_then(|i| page.hits().get(i))
        .map(|h| h.document.clone());
    move |s: &mut S, ev: &KeyEvent, _| {
        let intent = match ev.key {
            Key::Down => DocSearchIntent::FocusNext,
            Key::Up => DocSearchIntent::FocusPrevious,
            Key::Escape => DocSearchIntent::Clear,
            Key::Enter => match &open {
                Some(id) => DocSearchIntent::Open(id.clone()),
                None => return false,
            },
            _ => return false,
        };
        send(s, intent);
        true
    }
}
