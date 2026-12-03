//! Under the stage: the slide's layout and its speaker notes as a quiet
//! strip, parted from the stage by a hairline.

use systemprompt_ui_components::layout::edge;
use systemprompt_ui_components::locale::Catalogue;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col};
use systemprompt_ui_components::typography;

use super::model::{DeckLayout, DeckSlide, SlideDeck};
use super::words::{SlidesWords as W, one};

pub(super) const fn layout_word(layout: &DeckLayout) -> Option<W> {
    match layout {
        DeckLayout::TitleAndContent => Some(W::LayoutTitleAndContent),
        DeckLayout::Title => Some(W::LayoutTitle),
        DeckLayout::Blank => Some(W::LayoutBlank),
        DeckLayout::Other(_) => None,
    }
}

pub(super) fn about(t: &Tokens, deck: &SlideDeck, slide: &DeckSlide, size: SizeClass) -> El {
    let locale = deck.locale;
    let space = &t.layout.space;
    let name = match &slide.layout {
        DeckLayout::Other(name) => name.clone(),
        known => layout_word(known).map_or_else(String::new, |w| w.text(locale).to_owned()),
    };
    let mut notes = col()
        .key("slides-notes")
        .role("region")
        .label(W::Notes.text(locale))
        .w_full()
        .gap(space.xxs)
        .child(typography::meta(t, size, W::Notes.text(locale)));
    if slide.notes.is_empty() {
        notes = notes.child(typography::caption(t, size, W::NoNotes.text(locale)));
    }
    for line in &slide.notes {
        notes = notes.child(typography::body(t, size, line.clone()).wrap());
    }
    let mut about = col()
        .key("slides-about")
        .w_full()
        .gap(space.xs)
        .padding(space.md)
        .border_sides(
            [edge(t), space.none, space.none, space.none],
            t.kit.c.border_muted,
        )
        .child(typography::caption(
            t,
            size,
            one(W::Layout, locale, ("name", &name)),
        ));
    if deck.editable {
        about = about.child(typography::caption(t, size, W::Hint.text(locale)).wrap());
    }
    about.child(notes)
}
