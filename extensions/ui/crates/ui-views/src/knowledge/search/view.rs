//! The search drawn: the field with Ask, Filters and Clear, the filter
//! chips, the answer card, and the results or what stands in for them.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps, ButtonSize};
use systemprompt_ui_components::icon_button::{IconButtonKind, IconButtonProps};
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::notice::{Callout, CalloutTone};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::skeleton::{RowKind, skeleton_list};
use systemprompt_ui_components::text_field::TextFieldProps;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, LiveRegion, ScrollSpec, TextEdit, col, row};
use systemprompt_ui_components::theme::rune_kit::glyphs;
use systemprompt_ui_components::typography;

use super::answer::answer_card;
use super::filters::filters;
use super::hits::{hit, keys};
use super::model::{DocResults, DocSearch};
use super::{DocSearchHost, DocSearchIntent, SearchSend};
use crate::governance::touch_height;
use crate::knowledge::strings::{KnowledgeWords as W, one};
use crate::knowledge::tree::states;

pub const DOC_SEARCH_KEY: &str = "knowledge-search";

// Why: a skeleton of a few results while the search runs.
const SKELETON_ROWS: usize = 3;

// Why: the narrowest the field gets, in tall rows, before Ask and Filters
// wrap under it rather than squeezing it.
const FIELD_ROWS: f32 = 4.0;

type Cx = (Locale, SizeClass);

fn button<S: 'static>(
    t: &Tokens,
    (key, label, kind): (&str, &str, ButtonKind),
    size: SizeClass,
    (send, intent): (SearchSend<S>, DocSearchIntent),
) -> El {
    ButtonProps::new(key.to_owned(), label.to_owned())
        .kind(kind)
        .size(ButtonSize::Small)
        .view(t, move |s: &mut S| send(s, intent.clone()))
        .min_h(touch_height(t, size))
}

fn field<S: 'static>(
    t: &Tokens,
    page: &DocSearch,
    edit: &TextEdit,
    host: DocSearchHost<S>,
    size: SizeClass,
) -> El {
    let l = page.locale;
    let send = host.send;
    let input = TextFieldProps::new("doc-search-field", W::Search.text(l))
        .labelless()
        .placeholder(W::Search.text(l))
        .hint(W::SearchHint.text(l))
        .leading_icon(&glyphs::SEARCH)
        .view_with(t, edit, host.query, |input| {
            input.on_submit(move |s: &mut S, _| send(s, DocSearchIntent::Search))
        })
        .grow(1.0)
        .min_w(t.layout.row_tall * FIELD_ROWS)
        .min_h(touch_height(t, size));
    let filters = if page.filters_open {
        W::HideFilters
    } else {
        W::ShowFilters
    };
    let mut bar = row()
        .key("doc-search-bar")
        .w_full()
        .gap(t.layout.space.xs)
        .center_y()
        .flex_wrap()
        .child(input)
        .child(button(
            t,
            ("doc-search-ask", W::Ask.text(l), ButtonKind::Primary),
            size,
            (send, DocSearchIntent::Ask),
        ))
        .child(
            button(
                t,
                ("doc-search-filters", filters.text(l), ButtonKind::Secondary),
                size,
                (send, DocSearchIntent::ToggleFilters),
            )
            .expanded(page.filters_open),
        );
    if !page.query.is_empty() {
        bar = bar.child(
            IconButtonProps::new("doc-search-clear", &glyphs::CLOSE, W::Clear.text(l))
                .kind(IconButtonKind::Ghost)
                .view(t, move |s: &mut S| send(s, DocSearchIntent::Clear))
                .min_w(touch_height(t, size))
                .min_h(touch_height(t, size)),
        );
    }
    bar
}

fn results<S: 'static>(t: &Tokens, page: &DocSearch, (l, size): Cx, send: SearchSend<S>) -> El {
    match &page.results {
        DocResults::Idle => typography::caption(t, size, W::SearchHint.text(l))
            .key("doc-search-hint")
            .role("status")
            .wrap()
            .w_full(),
        DocResults::Searching => skeleton_list(
            t,
            "doc-search-searching",
            W::Searching.text(l),
            RowKind::Subtitled,
            SKELETON_ROWS,
        )
        .busy(true),
        DocResults::Ready { hits, .. } if hits.is_empty() => Callout::new(
            "doc-search-refusal",
            CalloutTone::Info,
            W::SearchResults.text(l),
            W::SearchEmpty.text(l),
        )
        .size_class(size)
        .build(t),
        DocResults::Ready { hits, text_only } => {
            let mut list = col()
                .key("doc-search-results")
                .role("list")
                .label(W::SearchResults.text(l))
                .w_full()
                .gap(t.layout.space.xxs)
                .focus_group()
                .on_key(keys(page, send))
                .child(
                    typography::meta(
                        t,
                        size,
                        one(W::ResultCount, l, ("count", &hits.len().to_string())),
                    )
                    .key("doc-search-count")
                    .role("status")
                    .live_region(LiveRegion::Polite),
                );
            if *text_only {
                list = list.child(
                    typography::caption(t, size, W::TextOnly.text(l))
                        .key("doc-search-text-only")
                        .wrap()
                        .w_full(),
                );
            }
            list.children(
                hits.iter()
                    .enumerate()
                    .map(|(i, h)| hit(t, (i, h, page.focus == Some(i)), (l, size), send)),
            )
        },
    }
}

pub fn knowledge_search<S: 'static>(
    t: &Tokens,
    page: &DocSearch,
    edit: &TextEdit,
    host: DocSearchHost<S>,
    size: SizeClass,
) -> El {
    let l = page.locale;
    let send = host.send;
    let retry = move |s: &mut S| send(s, DocSearchIntent::Retry);
    let mut root = col()
        .key(DOC_SEARCH_KEY)
        .role("search")
        .label(W::Search.text(l))
        .w_full()
        .min_h(t.layout.space.none)
        .gap(t.layout.space.sm)
        .child(field(t, page, edit, host, size));
    if page.filters_open {
        root = root.child(filters(t, page, size, send));
    }
    if let Some(state) = states::blocking(
        t,
        (&page.read, !page.hits().is_empty()),
        (l, size),
        ("doc-search", retry),
    ) {
        return root.child(state);
    }
    if let Some(strip) = states::strip(t, &page.read, (l, size), retry) {
        root = root.child(strip);
    }
    let mut body = col()
        .key("doc-search-body")
        .w_full()
        .grow(1.0)
        .min_h(t.layout.space.none)
        .gap(t.layout.space.sm)
        .scroll(ScrollSpec::default());
    let card = answer_card(t, &page.answer, (l, size), send);
    // Why: idle, the search is the field and its hint at their own height,
    // so the tree sits right under it; with results or an answer it takes
    // the column's height, which bounds the results' scroll viewport.
    if card.is_some() || !matches!(page.results, DocResults::Idle) {
        root = root.h_full();
    }
    body = body.children(card);
    root.child(body.child(results(t, page, (l, size), send)))
}
