//! The Brain page on the kit's page scaffold: availability, the tabs and the
//! panel shown.

use systemprompt_screens::brain::{Availability, BrainFailure, Load};
use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::chip::{Chip, ChipSize};
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::page::{Empty, Page, Place as PagePlace};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::tabs::TabsProps;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, TextEdit, col, row};

use super::activity::activity;
use super::facts::{facts_tab, frame};
use super::form::fact_form;
use super::graph::{graph_fills, graph_tab};
use super::model::{BrainLayout, BrainLink, BrainPage, BrainTab, Place};
use super::overview::overview;
use super::review::review;
use super::strings::BrainWords as W;
use super::{BrainHost, BrainIntent, Dispatch, strings};
use crate::drive::states::{StateWords, button, denied, failed, offline, placeholder_rows};
use crate::drive::touch_target;

pub const BRAIN_KEY: &str = "brain";
pub const TABS_KEY: &str = "brain-tabs";

const SKELETON_ROWS: usize = 6;
const CARD_LINES: usize = 3;
const CARDS_WIDE: usize = 3;

#[must_use]
pub fn tab_key(tab: BrainTab) -> String {
    format!("brain-panel-{}", tab_name(tab))
}

const fn tab_name(tab: BrainTab) -> &'static str {
    match tab {
        BrainTab::Overview => "overview",
        BrainTab::Facts => "facts",
        BrainTab::Graph => "graph",
        BrainTab::Activity => "activity",
        BrainTab::Review => "review",
    }
}

pub fn brain_page<S: 'static>(
    t: &Tokens,
    page: &BrainPage,
    edit: &TextEdit,
    host: BrainHost<S>,
    size: SizeClass,
) -> El {
    let locale = page.locale;
    let place = match page.place {
        Place::Centre => PagePlace::Centre,
        Place::Pane => PagePlace::Pane,
    };
    let title = if page.place == Place::Pane {
        ""
    } else {
        W::Brain.text(locale)
    };
    let mut scaffold = Page::new(BRAIN_KEY, title)
        .scrolls(!graph_fills(page, size) || page.availability != Availability::Ready)
        .place(place)
        .size_class(size)
        .locale(locale);
    if page.place == Place::Centre && !size.is_compact() {
        scaffold = scaffold.description(W::Description.text(locale));
    }
    if page.availability != Availability::Ready {
        return scaffold
            .child(gate(t, page.availability, (size, locale)))
            .build(t);
    }
    let refused = matches!(page.overview.failure(), Some(BrainFailure::Forbidden))
        || matches!(page.facts.failure(), Some(BrainFailure::Forbidden));
    if page.form.is_none() && page.facts.ready().is_some() && !refused {
        scaffold = scaffold.action(act(
            t,
            ("brain-add", W::AddFact.text(locale)),
            if page.tab == BrainTab::Review {
                ButtonKind::Secondary
            } else {
                ButtonKind::Primary
            },
            size,
            (host.send, BrainIntent::AddFact),
        ));
    }
    if let BrainLink::Offline { saved } = &page.link {
        let words = saved.as_deref().map_or_else(
            || W::Offline.text(locale).to_owned(),
            |when| strings::saved(locale, when),
        );
        scaffold = scaffold.child(offline(
            t,
            "brain-offline",
            W::OfflineTitle.text(locale),
            &words,
            size,
        ));
    }
    scaffold = scaffold.child(tabs(t, page, size, host.send));
    if let Some(form) = &page.form {
        scaffold = scaffold.child(fact_form(t, form, host, (size, locale)));
    }
    scaffold.child(panel(t, page, edit, host, size)).build(t)
}

fn panel<S: 'static>(
    t: &Tokens,
    page: &BrainPage,
    edit: &TextEdit,
    host: BrainHost<S>,
    size: SizeClass,
) -> El {
    let locale = page.locale;
    let body = match page.tab {
        BrainTab::Overview => overview(t, page, (size, locale), host.send),
        BrainTab::Facts => facts_tab(t, page, edit, host, size),
        BrainTab::Graph => graph_tab(t, page, (size, locale), host),
        BrainTab::Activity => activity(t, page, (size, locale), host.send),
        BrainTab::Review => review(t, page, (size, locale), host),
    };
    let lead = if graph_fills(page, size) {
        t.layout.space.lg
    } else {
        t.layout.space.none
    };
    col()
        .key(tab_key(page.tab))
        .role("tabpanel")
        .label(strings::tab(locale, page.tab))
        .w_full()
        .grow(1.0)
        .min_h(t.layout.space.none)
        .pt(lead)
        .gap(t.layout.space.md)
        .children(body)
}

fn narrow_tabs<S: 'static>(t: &Tokens, page: &BrainPage, size: SizeClass, send: Dispatch<S>) -> El {
    let locale = page.locale;
    row()
        .key(TABS_KEY)
        .role("group")
        .label(W::Tabs.text(locale))
        .w_full()
        .gap(t.layout.space.xs)
        .flex_wrap()
        .children(BrainTab::ALL.iter().map(|tab| {
            let picked = *tab;
            Chip::new(
                format!("brain-section-{}", tab_name(picked)),
                strings::tab(locale, picked),
            )
            .size(ChipSize::Sm)
            .selected(picked == page.tab)
            .size_class(size)
            .on_press(move |state: &mut S| send(state, BrainIntent::Tab(picked)))
            .build(t)
            .min_h(touch_target(t, size))
        }))
}

fn tabs<S: 'static>(t: &Tokens, page: &BrainPage, size: SizeClass, send: Dispatch<S>) -> El {
    let locale = page.locale;
    if size.is_compact() {
        return narrow_tabs(t, page, size, send);
    }
    let names = BrainTab::ALL
        .iter()
        .map(|tab| strings::tab(locale, *tab).to_owned())
        .collect();
    let at = BrainTab::ALL
        .iter()
        .position(|tab| *tab == page.tab)
        .unwrap_or_default();
    let keys = BrainTab::ALL
        .iter()
        .map(|tab| format!("brain-section-{}", tab_name(*tab)))
        .collect();
    let mut strip = TabsProps::new(TABS_KEY, W::Tabs.text(locale), names).tab_keys(keys);
    if page.place == Place::Pane || size != SizeClass::Wide {
        strip = strip.compact();
    }
    strip
        .selected(at)
        .panel(tab_key(page.tab))
        .view(t, move |s: &mut S, index| {
            if let Some(tab) = BrainTab::ALL.get(index) {
                send(s, BrainIntent::Tab(*tab));
            }
        })
}

pub(super) use super::reads::{intro, read_state, tiles};

pub(super) fn act<S: 'static>(
    t: &Tokens,
    (key, label): (&str, &str),
    kind: ButtonKind,
    size: SizeClass,
    (send, intent): (Dispatch<S>, BrainIntent),
) -> El {
    let props = ButtonProps::new(key.to_owned(), label.to_owned()).kind(kind);
    button(t, &props, size, move |s: &mut S| send(s, intent.clone()))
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

pub(super) fn fact_state<S: 'static>(
    t: &Tokens,
    page: &BrainPage,
    size: SizeClass,
    send: Dispatch<S>,
) -> Option<El> {
    let locale = page.locale;
    let words = |key, title, cause, next| StateWords {
        key,
        title,
        cause,
        next,
    };
    match &page.facts {
        Load::Idle | Load::Loading
            if page.layout == BrainLayout::Cards && page.place == Place::Centre =>
        {
            Some(tiles(
                t,
                page,
                ("brain-loading", SKELETON_ROWS, CARD_LINES, CARDS_WIDE),
                size,
            ))
        },
        Load::Idle | Load::Loading => Some(loading(t, (size, locale))),
        Load::Failed(BrainFailure::Forbidden) => Some(denied(
            t,
            &words(
                "brain-denied",
                W::DeniedTitle.text(locale),
                W::Denied.text(locale),
                W::NextDenied.text(locale),
            ),
            size,
            None,
        )),
        Load::Failed(failure) => {
            let retry = act(
                t,
                ("brain-retry", W::Retry.text(locale)),
                ButtonKind::Secondary,
                size,
                (send, BrainIntent::RetryLoad),
            );
            let next = if matches!(page.link, BrainLink::Offline { .. }) {
                W::NextLoad.text(locale)
            } else {
                strings::next(locale, *failure)
            };
            Some(failed(
                t,
                &words(
                    "brain-failed",
                    W::Unavailable.text(locale),
                    strings::failure(locale, *failure),
                    next,
                ),
                size,
                retry,
            ))
        },
        Load::Ready(facts) if facts.is_empty() => {
            let line = if page.searching || page.filters.iter().any(|f| f.on) {
                W::NoMatches.text(locale)
            } else {
                W::Empty.text(locale)
            };
            Some(Empty::new("brain-empty", W::Facts.text(locale), line).build(t, size))
        },
        Load::Ready(_) => None,
    }
}
