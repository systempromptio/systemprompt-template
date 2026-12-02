//! The Brain page in the working pane: its heading, then whether the Brain
//! can be used here (not admitted, not connected or turned off, each with
//! why and what to do about it, or checking), and when it can, the review
//! queue above the facts in one column at every size, since the pane is
//! narrow. Offline, the connection strip leads the page.

use systemprompt_screens::brain::{Availability, BrainFailure, Load};
use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, LiveRegion, ScrollSpec, TextEdit, col};
use systemprompt_ui_components::typography;

use super::facts::{frame, list, search};
use super::model::{BrainLink, BrainPage};
use super::proposals::queue;
use super::{BrainHost, BrainIntent, Dispatch, strings};
use crate::drive::states::{StateWords, button, denied, failed, more, offline, placeholder_rows};
use crate::governance::muted_line;

pub const BRAIN_KEY: &str = "brain";

const SKELETON_ROWS: usize = 6;
// Why: the facts are prose, so the page keeps the reading column's width.
const MAX_WIDTH: f32 = 820.0;

pub fn brain_page<S: 'static>(
    t: &Tokens,
    page: &BrainPage,
    edit: &TextEdit,
    host: BrainHost<S>,
    size: SizeClass,
) -> El {
    let s = &t.layout.space;
    // Why: the page lives in the narrow working pane, so it keeps the
    // compact gutter at every size.
    let gutter = s.md;
    let heading = typography::section_title(t, size, strings::BRAIN)
        .key("brain-title")
        .level(1);
    let parts = match page.availability {
        Availability::Ready => ready(t, page, edit, host, size),
        other => vec![gate(t, other, size)],
    };
    let column = col()
        .key("brain-column")
        .w_full()
        .max_w(MAX_WIDTH)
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
    button(t, &props, size, move |s: &mut S| send(s, intent.clone()))
}

// Why: a Brain that cannot be used says why and what would change that,
// as a calm callout; nothing here can change it, so it draws no button.
fn gate(t: &Tokens, availability: Availability, size: SizeClass) -> El {
    let (title, cause, next) = match availability {
        Availability::Checking | Availability::Ready => return loading(t, size),
        Availability::Withheld => (
            strings::WITHHELD_TITLE,
            strings::WITHHELD,
            strings::NEXT_WITHHELD,
        ),
        Availability::Detached => (
            strings::DETACHED_TITLE,
            strings::DETACHED,
            strings::NEXT_DETACHED,
        ),
        Availability::Disabled => (
            strings::DISABLED_TITLE,
            strings::DISABLED,
            strings::NEXT_DISABLED,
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
            let ask = page.ask.then(|| {
                act(
                    t,
                    ("brain-ask", strings::ASK_ACCESS),
                    ButtonKind::Secondary,
                    size,
                    (send, BrainIntent::AskForAccess),
                )
            });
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
            let words = if page.searching || page.filters.iter().any(|f| f.on) {
                strings::NO_MATCHES
            } else {
                strings::EMPTY
            };
            muted_line(t, "brain-empty", words, size)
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
    let send = host.send;
    let mut list = Vec::new();
    // Why: the search stands while the facts load, so the first fact lands
    // where the first placeholder stood.
    if page.facts.ready().is_some() || page.facts.is_loading() {
        list.push(search(t, edit, &page.filters, host, size));
    }
    if let Some(cause) = &page.invalid_search {
        list.push(
            muted_line(
                t,
                "brain-search-invalid",
                &strings::invalid_search(cause),
                size,
            )
            .live_region(LiveRegion::Polite),
        );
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
    if let Some(queue) = queue(t, &page.queue, size, send) {
        list.insert(0, queue);
    }
    list
}
