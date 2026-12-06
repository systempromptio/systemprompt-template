//! The Taxonomy tab: how the Brain is organised, read from what the page
//! already holds: the kinds with their use, the topics and how kinds link.

use std::collections::BTreeMap;

use systemprompt_screens::brain::Load;
use systemprompt_ui_components::chip::{Chip, ChipSize, ChipTone};
use systemprompt_ui_components::layout::SectionHeader;
use systemprompt_ui_components::list_row::ListRow;
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, row};

use super::graph_choices::kind_choices;
use super::model::{BrainPage, BrainTab, Place, SubjectGraph};
use super::page::{intro, read_state};
use super::strings::{MoreWords as M, count, number};
use super::{BrainIntent, Dispatch};
use crate::governance::muted_line;
use crate::transcript::RowRef;

pub(super) const TAXONOMY_KEY: &str = "brain-taxonomy";
const LOADING_ROWS: usize = 3;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct KindLink {
    pub from: String,
    pub to: String,
    pub via: String,
    pub count: usize,
}

#[must_use]
pub(super) fn kind_links(graph: &SubjectGraph) -> Vec<KindLink> {
    let kind_of: BTreeMap<&str, &str> = graph
        .nodes
        .iter()
        .map(|n| (n.id.as_str(), n.kind().unwrap_or_default()))
        .collect();
    let mut counted: BTreeMap<(&str, &str, &str), usize> = BTreeMap::new();
    for link in &graph.links {
        if link.from == link.to {
            continue;
        }
        let (Some(from), Some(to)) = (
            kind_of.get(link.from.as_str()),
            kind_of.get(link.to.as_str()),
        ) else {
            continue;
        };
        *counted
            .entry((*from, *to, link.label.as_str()))
            .or_default() += 1;
    }
    let mut out: Vec<KindLink> = counted
        .into_iter()
        .map(|((from, to, via), count)| KindLink {
            from: from.to_owned(),
            to: to.to_owned(),
            via: via.to_owned(),
            count,
        })
        .collect();
    out.sort_by(|a, b| b.count.cmp(&a.count).then_with(|| a.from.cmp(&b.from)));
    out
}

fn kinds<S: 'static>(t: &Tokens, page: &BrainPage, size: SizeClass, send: Dispatch<S>) -> El {
    let locale = page.locale;
    let choices = kind_choices(page);
    let never = |id: &str| {
        page.overview
            .ready()
            .and_then(|view| view.kinds.iter().find(|k| k.kind == id))
            .is_some_and(super::model::KindHealth::never_recalled)
    };
    let mut list = col()
        .key("taxonomy-kinds")
        .role("list")
        .label(M::TaxonomyKinds.text(locale))
        .w_full()
        .child(
            SectionHeader::new("taxonomy-kinds-head", M::TaxonomyKinds.text(locale))
                .count(choices.len())
                .build(t),
        );
    for choice in &choices {
        let at = RowRef(choice.id.clone());
        let mut line = ListRow::new(format!("taxonomy-kind-{}", choice.id), choice.name.clone())
            .tall()
            .size_class(size);
        if !choice.about.is_empty() {
            line = line.subtitle(choice.about.clone());
        }
        if let Some(n) = choice.count {
            line = line.meta(number(locale, n));
        }
        if never(&choice.id) {
            line = line.trailing(
                Chip::new(
                    format!("taxonomy-never-{}", choice.id),
                    M::NeverRecalledHead.text(locale),
                )
                .size(ChipSize::Sm)
                .tone(ChipTone::Warning)
                .size_class(size)
                .build(t),
            );
        }
        list = list.child(
            line.on_press(move |state: &mut S| send(state, BrainIntent::OpenKind(at.clone())))
                .build(t),
        );
    }
    list
}

fn topics<S: 'static>(t: &Tokens, page: &BrainPage, size: SizeClass, send: Dispatch<S>) -> El {
    let locale = page.locale;
    let whole = page.facts.ready().filter(|_| !page.more);
    let mut list = col()
        .key("taxonomy-topics")
        .role("list")
        .label(M::TaxonomyTopics.text(locale))
        .w_full()
        .child(
            SectionHeader::new("taxonomy-topics-head", M::TaxonomyTopics.text(locale))
                .count(page.topics.len())
                .build(t),
        );
    if page.topics.is_empty() {
        list = list.child(muted_line(
            t,
            "taxonomy-topics-none",
            M::TopicsEmpty.text(locale),
            size,
        ));
    }
    for topic in &page.topics {
        let id = topic.id.clone();
        let held = page.topic.as_deref() == Some(topic.id.as_str());
        let mut line = ListRow::new(format!("taxonomy-topic-{}", topic.id), topic.name.clone())
            .size_class(size);
        if !topic.description.is_empty() {
            line = line.subtitle(topic.description.clone()).tall();
        }
        if let Some(facts) = whole {
            let n = facts
                .iter()
                .filter(|f| f.topics.contains(&topic.id))
                .count();
            line = line.meta(count(locale, n));
        }
        list = list.child(
            line.on_press(move |state: &mut S| {
                if !held {
                    send(state, BrainIntent::Topic(RowRef(id.clone())));
                }
                send(state, BrainIntent::Tab(BrainTab::Facts));
            })
            .build(t),
        );
    }
    list
}

fn links<S: 'static>(t: &Tokens, page: &BrainPage, size: SizeClass, send: Dispatch<S>) -> El {
    let locale = page.locale;
    let mut list = col()
        .key("taxonomy-links")
        .role("list")
        .label(M::TaxonomyLinks.text(locale))
        .w_full();
    if let Some(state) = read_state(
        t,
        "taxonomy-links-read",
        &page.subjects.graph,
        (size, locale),
        (LOADING_ROWS, send),
    ) {
        let head = SectionHeader::new("taxonomy-links-head", M::TaxonomyLinks.text(locale));
        return list.child(head.build(t)).child(state);
    }
    let found = match &page.subjects.graph {
        Load::Ready(graph) => kind_links(graph),
        _ => Vec::new(),
    };
    list = list.child(
        SectionHeader::new("taxonomy-links-head", M::TaxonomyLinks.text(locale))
            .count(found.len())
            .build(t),
    );
    if found.is_empty() {
        return list.child(muted_line(
            t,
            "taxonomy-links-none",
            M::LinksEmpty.text(locale),
            size,
        ));
    }
    let name = |kind: &str| {
        if kind.is_empty() {
            M::Unsorted.text(locale).to_owned()
        } else {
            page.kind_name(kind).to_owned()
        }
    };
    list.children(found.iter().enumerate().map(|(i, link)| {
        ListRow::new(
            format!("taxonomy-link-{i}"),
            M::KindLink.say(
                locale,
                &[("from", &name(&link.from)), ("to", &name(&link.to))],
            ),
        )
        .subtitle(M::LinkVia.say(locale, &[("field", &link.via)]))
        .meta(count(locale, link.count))
        .size_class(size)
        .build(t)
    }))
}

pub(super) fn taxonomy<S: 'static>(
    t: &Tokens,
    page: &BrainPage,
    (size, locale): (SizeClass, Locale),
    send: Dispatch<S>,
) -> Vec<El> {
    let s = &t.layout.space;
    let mut out = vec![intro(
        t,
        "taxonomy-intro",
        M::TaxonomyIntro.text(locale),
        size,
    )];
    let lists = col()
        .key("taxonomy-side")
        .w_full()
        .gap(s.lg)
        .child(topics(t, page, size, send))
        .child(links(t, page, size, send));
    let wide = size == SizeClass::Wide && page.place == Place::Centre;
    if wide {
        out.push(
            row()
                .key(TAXONOMY_KEY)
                .w_full()
                .gap(s.lg)
                .items_start()
                .child(
                    col()
                        .grow(1.0)
                        .min_w(s.none)
                        .child(kinds(t, page, size, send)),
                )
                .child(col().grow(1.0).min_w(s.none).child(lists)),
        );
    } else {
        out.push(
            col()
                .key(TAXONOMY_KEY)
                .w_full()
                .gap(s.lg)
                .child(kinds(t, page, size, send))
                .child(lists),
        );
    }
    out.push(muted_line(
        t,
        "taxonomy-gaps",
        M::TaxonomyGaps.text(locale),
        size,
    ));
    out
}

#[cfg(test)]
#[path = "taxonomy_tests.rs"]
mod tests;
