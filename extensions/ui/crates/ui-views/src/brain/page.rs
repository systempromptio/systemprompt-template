//! The Brain page: its heading, then whether the Brain can be used here (not
//! admitted, not connected or turned off, each with why and what to do about
//! it, or checking), and when it can, the review queue above the facts.
//! Offline, the connection strip leads the page.
//!
//! In the working pane the facts are one column of rows, since the pane is
//! narrow. In the centre they are cards or the graph, as the page's own
//! switch says, in a wider column.

use systemprompt_screens::brain::{Availability, BrainFailure, Load};
use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::tabs::segmented::SegmentedProps;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, LiveRegion, ScrollSpec, TextEdit, col, row};
use systemprompt_ui_components::typography;

use super::cards::cards;
use super::facts::{frame, list, search};
use super::graph::fact_graph;
use super::model::{BrainLayout, BrainLink, BrainPage, FactRow, Place};
use super::proposals::queue;
use super::strings::BrainWords as W;
use super::{BrainHost, BrainIntent, Dispatch, strings};
use crate::drive::states::{StateWords, button, denied, failed, more, offline, placeholder_rows};
use crate::governance::muted_line;

pub const BRAIN_KEY: &str = "brain";

const SKELETON_ROWS: usize = 6;
// Why: the facts are prose, so the page keeps the reading column's width.
const MAX_WIDTH: f32 = 820.0;
// Why: in the centre the facts are cards three or four abreast, or a graph
// that wants the room, so the column runs wider than prose would.
const CENTRE_MAX_WIDTH: f32 = 1360.0;

pub fn brain_page<S: 'static>(
    t: &Tokens,
    page: &BrainPage,
    edit: &TextEdit,
    host: BrainHost<S>,
    size: SizeClass,
) -> El {
    let locale = page.locale;
    let s = &t.layout.space;
    // Why: in the narrow working pane the page keeps the compact gutter at
    // every size; in the centre it takes the page's own.
    let centre = page.place == Place::Centre;
    let gutter = if centre && !size.is_compact() {
        s.lg
    } else {
        s.md
    };
    let max_width = if centre { CENTRE_MAX_WIDTH } else { MAX_WIDTH };
    let heading = typography::section_title(t, size, W::Brain.text(locale))
        .key("brain-title")
        .level(1);
    let parts = match page.availability {
        Availability::Ready => ready(t, page, edit, host, size),
        other => vec![gate(t, other, (size, locale))],
    };
    let column = col()
        .key("brain-column")
        .w_full()
        .max_w(max_width)
        .px(gutter)
        .pt(s.md)
        .pb(s.lg)
        .gap(s.md)
        .child(heading)
        .children(parts);
    let mut region = col()
        .key(BRAIN_KEY)
        .role("region")
        .label(W::Brain.text(locale))
        .w_full()
        .h_full()
        .min_h(s.none)
        .scroll(ScrollSpec::default())
        .scroll_edge_fade(s.lg)
        .items_center();
    if let (Availability::Ready, BrainLink::Offline { saved }) = (page.availability, &page.link) {
        let words = saved.as_deref().map_or_else(
            || W::Offline.text(locale).to_owned(),
            |when| strings::saved(locale, when),
        );
        region = region.child(offline(
            t,
            "brain-offline",
            W::OfflineTitle.text(locale),
            &words,
            size,
        ));
    }
    region.child(column)
}

fn loading(t: &Tokens, (size, locale): (SizeClass, Locale)) -> El {
    placeholder_rows(
        t,
        "brain-loading",
        W::Loading.text(locale),
        SKELETON_ROWS,
        |i| frame(t, format!("brain-loading-row-{i}"), size),
    )
}

fn act<S: 'static>(
    t: &Tokens,
    (key, label): (&str, &str),
    kind: ButtonKind,
    size: SizeClass,
    (send, intent): (Dispatch<S>, BrainIntent),
) -> El {
    let props = ButtonProps::new(key.to_owned(), label.to_owned()).kind(kind);
    button(t, &props, size, move |s: &mut S| send(s, intent.clone()))
}

// Why: a Brain that cannot be used says why and what would change that,
// as a calm callout; nothing here can change it, so it draws no button.
fn gate(t: &Tokens, availability: Availability, (size, locale): (SizeClass, Locale)) -> El {
    let (title, cause, next) = match availability {
        Availability::Checking | Availability::Ready => return loading(t, (size, locale)),
        Availability::Withheld => (
            W::WithheldTitle.text(locale),
            W::Withheld.text(locale),
            W::NextWithheld.text(locale),
        ),
        Availability::Detached => (
            W::DetachedTitle.text(locale),
            W::Detached.text(locale),
            W::NextDetached.text(locale),
        ),
        Availability::Disabled => (
            W::DisabledTitle.text(locale),
            W::Disabled.text(locale),
            W::NextDisabled.text(locale),
        ),
    };
    let words = StateWords {
        key: "brain-off",
        title,
        cause,
        next,
    };
    denied(t, &words, size, None)
}

fn facts<S: 'static>(t: &Tokens, page: &BrainPage, size: SizeClass, host: BrainHost<S>) -> El {
    let send = host.send;
    let words = |key, title, cause, next| StateWords {
        key,
        title,
        cause,
        next,
    };
    let locale = page.locale;
    let offline_now = matches!(page.link, BrainLink::Offline { .. });
    match &page.facts {
        Load::Idle | Load::Loading => loading(t, (size, locale)),
        Load::Failed(BrainFailure::Forbidden) => {
            let ask = page.ask.then(|| {
                act(
                    t,
                    ("brain-ask", W::AskAccess.text(locale)),
                    ButtonKind::Secondary,
                    size,
                    (send, BrainIntent::AskForAccess),
                )
            });
            denied(
                t,
                &words(
                    "brain-denied",
                    W::DeniedTitle.text(locale),
                    W::Denied.text(locale),
                    W::NextDenied.text(locale),
                ),
                size,
                ask,
            )
        },
        Load::Failed(failure) => {
            let retry = act(
                t,
                ("brain-retry", W::Retry.text(locale)),
                ButtonKind::Secondary,
                size,
                (send, BrainIntent::RetryLoad),
            );
            let next = if offline_now {
                W::NextLoad.text(locale)
            } else {
                strings::next(locale, *failure)
            };
            failed(
                t,
                &words(
                    "brain-failed",
                    W::Unavailable.text(locale),
                    strings::failure(locale, *failure),
                    next,
                ),
                size,
                retry,
            )
        },
        Load::Ready(facts) if facts.is_empty() => {
            let words = if page.searching || page.filters.iter().any(|f| f.on) {
                W::NoMatches.text(locale)
            } else {
                W::Empty.text(locale)
            };
            muted_line(t, "brain-empty", words, size)
        },
        Load::Ready(facts) => laid_out(t, page, facts, size, host),
    }
}

// Why: the same facts as rows in the narrow pane, and in the centre as
// cards or the graph, whichever the page's switch says.
fn laid_out<S: 'static>(
    t: &Tokens,
    page: &BrainPage,
    facts: &[FactRow],
    size: SizeClass,
    host: BrainHost<S>,
) -> El {
    let at = (size, page.locale);
    match (page.place, page.layout) {
        (Place::Pane, _) => list(t, facts, page.selected.as_ref(), at, host.send),
        (Place::Centre, BrainLayout::Cards) => cards(t, page, facts, at, host.send),
        (Place::Centre, BrainLayout::Graph) => fact_graph(t, page, facts, at, host),
    }
}

// Why: the centre's own switch between the cards and the graph.
fn layouts<S: 'static>(t: &Tokens, page: &BrainPage, send: Dispatch<S>) -> El {
    let locale = page.locale;
    let options = BrainLayout::ALL
        .iter()
        .map(|layout| strings::layout(locale, *layout).to_owned())
        .collect();
    let picked = BrainLayout::ALL.iter().position(|l| *l == page.layout);
    let control = SegmentedProps::new("brain-layout", W::View.text(locale), options)
        .selected(picked)
        .view(t, move |state: &mut S, index: usize| {
            if let Some(layout) = BrainLayout::ALL.get(index) {
                send(state, BrainIntent::Show(*layout));
            }
        });
    row().key("brain-layouts").w_full().child(control)
}

fn ready<S: 'static>(
    t: &Tokens,
    page: &BrainPage,
    edit: &TextEdit,
    host: BrainHost<S>,
    size: SizeClass,
) -> Vec<El> {
    let send = host.send;
    let locale = page.locale;
    let mut list = Vec::new();
    // Why: the search stands while the facts load, so the first fact lands
    // where the first placeholder stood.
    if page.facts.ready().is_some() || page.facts.is_loading() {
        if page.place == Place::Centre {
            list.push(layouts(t, page, send));
        }
        list.push(search(t, edit, &page.filters, host, (size, locale)));
    }
    if let Some(cause) = &page.invalid_search {
        list.push(
            muted_line(
                t,
                "brain-search-invalid",
                &strings::invalid_search(locale, cause),
                size,
            )
            .live_region(LiveRegion::Polite),
        );
    }
    list.push(facts(t, page, size, host));
    if page.more && page.facts.ready().is_some_and(|f| !f.is_empty()) {
        let load = act(
            t,
            ("brain-more", W::LoadMore.text(locale)),
            ButtonKind::Secondary,
            size,
            (send, BrainIntent::LoadMore),
        );
        list.push(more(t, "brain-partial", W::MoreToLoad.text(locale), load));
    }
    if let Some(queue) = queue(t, &page.queue, (size, locale), send) {
        list.insert(0, queue);
    }
    list
}
