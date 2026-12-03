//! The search's filters: a chip per space with All spaces, and a chip per
//! language with Any language.

use systemprompt_ui_components::chip::{Chip, ChipSize};
use systemprompt_ui_components::locale::Catalogue;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, row};

use super::model::DocSearch;
use super::{DocSearchIntent, SearchSend};
use crate::governance::touch_height;
use crate::knowledge::strings::KnowledgeWords as W;
use crate::transcript::RowRef;

fn chip<S: 'static>(
    t: &Tokens,
    (key, label, on): (String, String, bool),
    size: SizeClass,
    (send, intent): (SearchSend<S>, DocSearchIntent),
) -> El {
    Chip::new(key, label)
        .size(ChipSize::Md)
        .selected(on)
        .size_class(size)
        .on_press(move |s: &mut S| send(s, intent.clone()))
        .build(t)
        .min_h(touch_height(t, size))
}

pub(super) fn filters<S: 'static>(
    t: &Tokens,
    page: &DocSearch,
    size: SizeClass,
    send: SearchSend<S>,
) -> El {
    let l = page.locale;
    let f = &page.filters;
    let spaces = row()
        .key("doc-search-filter-spaces")
        .role("group")
        .label(W::Spaces.text(l))
        .gap(t.layout.space.xs)
        .flex_wrap()
        .child(chip(
            t,
            (
                "doc-search-space-all".to_owned(),
                W::AllSpaces.text(l).to_owned(),
                f.all_spaces(),
            ),
            size,
            (send, DocSearchIntent::AllSpaces),
        ))
        .children(f.spaces.iter().map(|s| {
            chip(
                t,
                (
                    format!("doc-search-space-{}", s.id.as_str()),
                    s.name.clone(),
                    s.on,
                ),
                size,
                (send, DocSearchIntent::ToggleSpace(s.id.clone())),
            )
        }));
    let languages = row()
        .key("doc-search-filter-language")
        .role("group")
        .label(W::Language.text(l))
        .gap(t.layout.space.xs)
        .flex_wrap()
        .child(chip(
            t,
            (
                "doc-search-language-any".to_owned(),
                W::AnyLanguage.text(l).to_owned(),
                f.language.is_none(),
            ),
            size,
            (send, DocSearchIntent::AnyLanguage),
        ))
        .children(f.languages.iter().map(|lang| {
            let on = f.language.as_ref() == Some(lang);
            chip(
                t,
                (format!("doc-search-language-{lang}"), lang.clone(), on),
                size,
                (send, DocSearchIntent::PickLanguage(RowRef(lang.clone()))),
            )
        }));
    col()
        .key("doc-search-filter")
        .role("group")
        .label(W::Filters.text(l))
        .w_full()
        .gap(t.layout.space.xs)
        .child(spaces)
        .child(languages)
}
