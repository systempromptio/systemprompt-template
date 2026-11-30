//! The Brain page in the main area: its heading, then whether the Brain can
//! be used here (off, not enabled for this instance and how to enable it,
//! or checking), and when it can, the review queue above the facts. At
//! Wide the queue and the facts stand in two columns, the queue leading.
//! Offline, the connection strip leads the page.

use systemprompt_harness::client::screen::brain::{Availability, BrainFailure, Load};
use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, ScrollSpec, TextEdit, col, row};
use systemprompt_ui_components::theme::rune_kit::glyphs;
use systemprompt_ui_components::typography;

use super::facts::{frame, list, search};
use super::model::{BrainLink, BrainPage};
use super::proposals::queue;
use super::{BrainHost, BrainIntent, Dispatch, strings};
use crate::drive::states::{
    StateWords, button, denied, empty, failed, more, offline, placeholder_rows,
};

pub const BRAIN_KEY: &str = "brain";

const SKELETON_ROWS: usize = 6;
// Why: the facts are prose, so the page keeps the reading column's width.
const MAX_WIDTH: f32 = 820.0;
// Why: at Wide the two columns side by side: the queue's cards at a
// card's measure beside the facts at the reading column's.
const WIDE_WIDTH: f32 = 1240.0;
const QUEUE_SHARE: f32 = 0.4;

pub fn brain_page<S: 'static>(
    t: &Tokens,
    page: &BrainPage,
    edit: &TextEdit,
    host: BrainHost<S>,
    size: SizeClass,
) -> El {
    let s = &t.layout.space;
    let gutter = if size.is_compact() { s.md } else { s.lg };
    let heading = typography::page_title(t, size, strings::BRAIN)
        .key("brain-title")
        .level(1);
    let wide = size == SizeClass::Wide && page.availability == Availability::Ready;
    let parts = match page.availability {
        Availability::Ready => ready(t, page, edit, host, size),
        other => vec![gate(t, other, host.send, size)],
    };
    let column = col()
        .key("brain-column")
        .w_full()
        .max_w(if wide { WIDE_WIDTH } else { MAX_WIDTH })
        .px(gutter)
        .pt(s.md)
        .pb(s.lg)
        .gap(s.md)
        .child(heading)
        .children(parts);
    let mut region = col()
        .key(BRAIN_KEY)
        .role("region")
        .label(strings::BRAIN)
        .w_full()
        .h_full()
        .min_h(s.none)
        .scroll(ScrollSpec::default())
        .scroll_edge_fade(s.lg)
        .items_center();
    if let (Availability::Ready, BrainLink::Offline { saved }) = (page.availability, &page.link) {
        let words = saved
            .as_deref()
            .map_or_else(|| strings::OFFLINE.to_owned(), strings::saved);
        region = region.child(offline(
            t,
            "brain-offline",
            strings::OFFLINE_TITLE,
            &words,
            size,
        ));
    }
    region.child(column)
}

fn loading(t: &Tokens, size: SizeClass) -> El {
    placeholder_rows(t, "brain-loading", strings::LOADING, SKELETON_ROWS, |i| {
        frame(t, format!("brain-loading-row-{i}"), size)
    })
}

fn act<S: 'static>(
    t: &Tokens,
    (key, label): (&str, &str),
    kind: ButtonKind,
    size: SizeClass,
    (send, intent): (Dispatch<S>, BrainIntent),
) -> El {
    let props = ButtonProps::new(key.to_owned(), label.to_owned()).kind(kind);
    button(t, props, size, move |s: &mut S| send(s, intent.clone()))
}

fn gate<S: 'static>(
    t: &Tokens,
    availability: Availability,
    send: Dispatch<S>,
    size: SizeClass,
) -> El {
    let (title, body) = match availability {
        Availability::Checking | Availability::Ready => return loading(t, size),
        Availability::Withheld => (strings::WITHHELD_TITLE, strings::WITHHELD_BODY),
        Availability::Detached => (strings::DETACHED_TITLE, strings::DETACHED_BODY),
        Availability::Disabled => (strings::DISABLED_TITLE, strings::DISABLED_BODY),
    };
    let open = act(
        t,
        ("brain-open-instance", strings::OPEN_INSTANCE),
        ButtonKind::Primary,
        size,
        (send, BrainIntent::OpenInstance),
    );
    let words = StateWords {
        key: "brain-off",
        title,
        cause: body,
        next: "",
    };
    empty(t, &words, &glyphs::SPARKLE, Some(open))
}

fn facts<S: 'static>(t: &Tokens, page: &BrainPage, size: SizeClass, send: Dispatch<S>) -> El {
    let words = |key, title, cause, next| StateWords {
        key,
        title,
        cause,
        next,
    };
    let offline_now = matches!(page.link, BrainLink::Offline { .. });
    match &page.facts {
        Load::Idle | Load::Loading => loading(t, size),
        Load::Failed(BrainFailure::Forbidden) => {
            let ask = act(
                t,
                ("brain-ask", strings::ASK_ACCESS),
                ButtonKind::Secondary,
                size,
                (send, BrainIntent::AskForAccess),
            );
            denied(
                t,
                &words(
                    "brain-denied",
                    strings::DENIED_TITLE,
                    strings::DENIED,
                    strings::NEXT_DENIED,
                ),
                size,
                ask,
            )
        },
        Load::Failed(failure) => {
            let retry = act(
                t,
                ("brain-retry", strings::RETRY),
                ButtonKind::Secondary,
                size,
                (send, BrainIntent::RetryLoad),
            );
            let next = if offline_now {
                strings::NEXT_LOAD
            } else {
                strings::next(*failure)
            };
            failed(
                t,
                &words(
                    "brain-failed",
                    strings::UNAVAILABLE,
                    strings::failure(*failure),
                    next,
                ),
                size,
                retry,
            )
        },
        Load::Ready(facts) if facts.is_empty() => {
            if page.searching || page.filters.iter().any(|f| f.on) {
                let clear = act(
                    t,
                    ("brain-clear", strings::CLEAR_FILTERS),
                    ButtonKind::Secondary,
                    size,
                    (send, BrainIntent::ClearFilters),
                );
                let said = words(
                    "brain-empty",
                    strings::NO_MATCHES_TITLE,
                    strings::NO_MATCHES_BODY,
                    "",
                );
                empty(t, &said, &glyphs::SEARCH, Some(clear))
            } else {
                // Why: facts arrive through accepted proposals; the state says
                // so, and there is nothing to press until one is waiting.
                let said = words("brain-empty", strings::EMPTY_TITLE, strings::EMPTY_BODY, "");
                empty(t, &said, &glyphs::SPARKLE, None)
            }
        },
        Load::Ready(facts) => list(t, facts, page.selected.as_ref(), size, send),
    }
}

fn ready<S: 'static>(
    t: &Tokens,
    page: &BrainPage,
    edit: &TextEdit,
    host: BrainHost<S>,
    size: SizeClass,
) -> Vec<El> {
    let s = &t.layout.space;
    let send = host.send;
    let mut list = Vec::new();
    // Why: the search stands while the facts load, so the first fact lands
    // where the first placeholder stood.
    if page.facts.ready().is_some() || page.facts.is_loading() {
        list.push(search(t, edit, &page.filters, host, size));
    }
    list.push(facts(t, page, size, send));
    if page.more && page.facts.ready().is_some_and(|f| !f.is_empty()) {
        let load = act(
            t,
            ("brain-more", strings::LOAD_MORE),
            ButtonKind::Secondary,
            size,
            (send, BrainIntent::LoadMore),
        );
        list.push(more(t, "brain-partial", strings::MORE_TO_LOAD, load));
    }
    let Some(queue) = queue(t, &page.queue, size, send) else {
        return list;
    };
    if size != SizeClass::Wide {
        list.insert(0, queue);
        return list;
    }
    vec![
        row()
            .key("brain-columns")
            .w_full()
            .gap(s.lg)
            .child(
                col()
                    .key("brain-queue-column")
                    .w_frac(QUEUE_SHARE)
                    .child(queue),
            )
            .child(
                col()
                    .key("brain-facts-column")
                    .grow(1.0)
                    .shrink()
                    .min_w(s.none)
                    .gap(s.md)
                    .children(list),
            ),
    ]
}
