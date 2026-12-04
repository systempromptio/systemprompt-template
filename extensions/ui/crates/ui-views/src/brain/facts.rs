//! The facts of the Facts tab, grouped by kind as rows or cards.

use std::collections::BTreeMap;

use systemprompt_ui_components::button::ButtonKind;
use systemprompt_ui_components::chip::{Chip, ChipSize, ChipTone};
use systemprompt_ui_components::layout::SectionHeader;
use systemprompt_ui_components::list_row::ListRow;
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::multiselect::Pick;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, LiveRegion, TextEdit, col, el, icon, row};
use systemprompt_ui_components::theme::rune_kit::glyphs;

use super::cards::cards;
use super::detail::FACT_HEADING_KEY;
use super::model::{BrainLayout, BrainPage, FactRow, FactState, Place};
use super::page::{act, fact_state, intro};
use super::strings::{BrainWords as W, MoreWords as M};
use super::toolbar::toolbar;
use super::{BrainHost, BrainIntent, Dispatch, strings};
use crate::drive::states::more;
use crate::drive::{ago_words, touch_target};
use crate::governance::muted_line;

pub const FACTS_KEY: &str = "brain-facts";
pub(crate) const FACT_SEARCH_KEY: &str = "brain-search";

#[must_use]
pub fn fact_key(id: &str) -> String {
    format!("fact-{id}")
}

pub(super) fn frame(t: &Tokens, key: String, size: SizeClass) -> El {
    let s = &t.layout.space;
    row()
        .key(key)
        .w_full()
        .min_h(t.layout.row_tall.max(touch_target(t, size)))
        .px(s.md)
        .py(s.xs)
        .gap(s.md)
        .center_y()
        .radius(t.kit.radius.md)
}

pub(super) const fn tone(state: FactState) -> ChipTone {
    match state {
        FactState::Confirmed => ChipTone::Success,
        FactState::Disputed => ChipTone::Danger,
        FactState::Stale => ChipTone::Warning,
        FactState::Candidate | FactState::Proposed => ChipTone::Info,
        FactState::Superseded | FactState::Retired => ChipTone::Neutral,
    }
}

pub(super) fn status_chip(t: &Tokens, fact: &FactRow, (size, locale): (SizeClass, Locale)) -> El {
    Chip::new("status", strings::status(locale, fact.status))
        .size(ChipSize::Sm)
        .tone(tone(fact.status))
        .size_class(size)
        .build(t)
}

#[must_use]
pub(super) fn shown<'a>(
    facts: &'a [FactRow],
    kinds: &Pick,
    topic: Option<&str>,
) -> Vec<&'a FactRow> {
    facts
        .iter()
        .filter(|f| match kinds {
            Pick::All => true,
            Pick::Some(picked) => picked.contains(&f.kind),
        })
        .filter(|f| topic.is_none_or(|on| f.topics.iter().any(|t| t == on)))
        .collect()
}

#[must_use]
pub(super) fn grouped<'a>(facts: &[&'a FactRow]) -> Vec<(&'a str, Vec<&'a FactRow>)> {
    let mut groups: BTreeMap<&str, Vec<&FactRow>> = BTreeMap::new();
    for fact in facts {
        groups.entry(fact.kind.as_str()).or_default().push(fact);
    }
    groups.into_iter().collect()
}

pub(super) fn facts_tab<S: 'static>(
    t: &Tokens,
    page: &BrainPage,
    edit: &TextEdit,
    host: BrainHost<S>,
    size: SizeClass,
) -> Vec<El> {
    let locale = page.locale;
    let mut out = vec![intro(t, "facts-intro", M::FactsIntro.text(locale), size)];
    if page.facts.ready().is_some() || page.facts.is_loading() {
        out.push(toolbar(t, page, edit, host, size));
    }
    if let Some(cause) = &page.invalid_search {
        out.push(
            muted_line(
                t,
                "brain-search-invalid",
                &strings::invalid_search(locale, cause),
                size,
            )
            .live_region(LiveRegion::Polite),
        );
    }
    out.push(fact_state(t, page, size, host.send).unwrap_or_else(|| {
        let facts = page.facts.ready().map_or(&[][..], Vec::as_slice);
        groups(
            t,
            page,
            &shown(facts, &page.kinds, page.topic.as_deref()),
            size,
            host.send,
        )
    }));
    if page.more && page.facts.ready().is_some_and(|f| !f.is_empty()) {
        let load = act(
            t,
            ("brain-more", W::LoadMore.text(locale)),
            ButtonKind::Secondary,
            size,
            (host.send, BrainIntent::LoadMore),
        );
        out.push(more(t, "brain-partial", W::MoreToLoad.text(locale), load));
    }
    out
}

fn groups<S: 'static>(
    t: &Tokens,
    page: &BrainPage,
    facts: &[&FactRow],
    size: SizeClass,
    send: Dispatch<S>,
) -> El {
    let locale = page.locale;
    let mut root = col()
        .key(FACTS_KEY)
        .role("list")
        .label(W::Facts.text(locale))
        .w_full()
        .gap(t.layout.space.md)
        .focus_group();
    if facts.is_empty() {
        return root.child(muted_line(
            t,
            "brain-no-kind",
            W::NoMatches.text(locale),
            size,
        ));
    }
    for (kind, members) in grouped(facts) {
        let head = SectionHeader::new(format!("kind-{kind}"), page.kind_name(kind))
            .count(members.len())
            .build(t);
        let body = if page.place == Place::Pane || page.layout == BrainLayout::List {
            list(t, page, (kind, &members), size, send)
        } else {
            cards(t, page, (kind, &members), (size, locale), send)
        };
        root = root.child(
            col()
                .key(format!("group-{kind}"))
                .w_full()
                .gap(t.layout.space.xs)
                .child(head)
                .child(body),
        );
    }
    root
}

fn list<S: 'static>(
    t: &Tokens,
    page: &BrainPage,
    (kind, facts): (&str, &[&FactRow]),
    size: SizeClass,
    send: Dispatch<S>,
) -> El {
    let locale = page.locale;
    col()
        .key(format!("rows-{kind}"))
        .w_full()
        .children(facts.iter().map(|fact| {
            let ago = ago_words(locale, fact.when.ago_ms);
            let id = fact.id.clone();
            let compact = size.is_compact();
            let from = strings::from(locale, &fact.source, &ago);
            let subtitle = if compact {
                strings::description(locale, false, strings::status(locale, fact.status), &from)
            } else {
                from
            };
            let mut trailing = row().key("trailing").gap(t.layout.space.xs).center_y();
            if !compact {
                trailing = trailing.child(status_chip(t, fact, (size, locale)));
            }
            let mut star = el()
                .key("star-slot")
                .size(t.icons.sm, t.icons.sm)
                .center()
                .a11y_hidden();
            if fact.pinned {
                star = star.child(
                    icon(&glyphs::STAR_FILLED, t.icons.sm)
                        .color(t.kit.c.icon_muted)
                        .a11y_hidden(),
                );
            }
            trailing = trailing.child(star);
            let built = ListRow::new(fact_key(fact.id.as_str()), fact.statement.clone())
                .subtitle(subtitle)
                .trailing(trailing)
                .selected(page.selected.as_ref() == Some(&fact.id))
                .tall()
                .size_class(size)
                .build(t)
                .focusable(true);
            t.kit
                .interactive(built)
                .focus_ring(
                    systemprompt_ui_components::focus::width(t),
                    t.layout.space.none,
                    systemprompt_ui_components::focus::color(t),
                )
                .on_press_tx(move |state: &mut S, tx| {
                    send(state, BrainIntent::OpenFact(id.clone()));
                    let ring = tx.focus_visible();
                    tx.focus_when_shown(FACT_HEADING_KEY, ring);
                })
                .role("listitem")
                .description(strings::description(
                    locale,
                    fact.pinned,
                    strings::status(locale, fact.status),
                    &strings::fact_meta(locale, &fact.kind_name, &fact.source, &fact.when.absolute),
                ))
        }))
}
