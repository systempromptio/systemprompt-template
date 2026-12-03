//! The filmstrip rail: one thumbnail per slide (its number, and its shapes at
//! thumbnail size with their first words), picked by a press and reordered
//! by the kit's drag list, its move menu or Alt with an arrow, with an add
//! button at its end.

use systemprompt_ui_components::drag_list::{Axis, DragItem, DragList, DragState};
use systemprompt_ui_components::icon_button::{IconButtonKind, IconButtonProps};
use systemprompt_ui_components::layout::edge;
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::surface::{Elevation, Notch, shape as surface};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, ScrollSpec, col, row};
use systemprompt_ui_components::theme::rune_kit::glyphs as kit_glyphs;
use systemprompt_ui_components::{focus, typography};

use super::geometry::{DeckScale, SLIDE_HEIGHT, SLIDE_WIDTH};
use super::model::{DeckSlide, SlideDeck};
use super::shape::{placed, words};
use super::words::{SlidesWords as W, one};
use super::{SlidesHost, SlidesIntent, SlidesState, dispatch, send};
use crate::transcript::RowRef;

fn film<S: SlidesHost>(s: &mut S) -> &mut DragState {
    s.slides().state.film_mut()
}

fn moved<S: SlidesHost>(s: &mut S, from: usize, to: usize) {
    let op = {
        let a = s.slides();
        a.state.reorder(a.deck, from, to)
    };
    send(s, op);
}

pub(super) fn filmstrip<S: SlidesHost>(
    t: &Tokens,
    deck: &SlideDeck,
    state: &SlidesState,
    size: SizeClass,
    layer: &mut Vec<El>,
) -> El {
    let space = &t.layout.space;
    let compact = size == SizeClass::Compact;
    let thumb_width = if compact {
        t.layout.sidebar_width / 2.0
    } else {
        space.sm.mul_add(-2.0, t.layout.sidebar_width - space.xxl)
    };
    let scale = DeckScale::fit(thumb_width, thumb_width);
    let mut list = DragList::new(
        "slides-film",
        W::Filmstrip.text(deck.locale),
        film::<S>,
        moved::<S>,
    )
    .axis(if compact {
        Axis::Horizontal
    } else {
        Axis::Vertical
    })
    .locale(deck.locale)
    .size_class(size)
    .disabled(!deck.editable || compact);
    for (i, slide) in deck.slides.iter().enumerate() {
        let label = one(W::Slide, deck.locale, ("number", &(i + 1).to_string()));
        list = list.item(DragItem {
            id: slide.id.as_str().to_owned(),
            label,
            body: thumb::<S>(
                t,
                slide,
                (i, i == state.current()),
                scale,
                (size, deck.locale),
            ),
        });
    }
    let mut strip = col()
        .key("slides-filmstrip")
        .role("navigation")
        .label(W::Filmstrip.text(deck.locale))
        .padding(space.sm)
        .gap(space.sm)
        .scroll(ScrollSpec::default())
        .child(list.build(t, &state.film, layer));
    if deck.editable {
        strip = strip.child(add::<S>(t, (size, deck.locale)));
    }
    let rule = t.kit.c.border_muted;
    if compact {
        strip
            .w_full()
            .border_sides([space.none, space.none, edge(t), space.none], rule)
    } else {
        strip
            .w(t.layout.sidebar_width)
            .h_full()
            .min_h(space.none)
            .border_sides([space.none, edge(t), space.none, space.none], rule)
    }
}

fn add<S: SlidesHost>(t: &Tokens, (size, locale): (SizeClass, Locale)) -> El {
    let button = IconButtonProps::new(
        "slides-film-add",
        &kit_glyphs::PLUS,
        W::AddSlide.text(locale),
    )
    .kind(IconButtonKind::Ghost)
    .view(t, |s: &mut S| dispatch(s, &SlidesIntent::AddSlide))
    .min_h(size.hit_target(t))
    .min_w(size.hit_target(t));
    row().key("slides-film-end").w_full().center().child(button)
}

fn thumb<S: SlidesHost>(
    t: &Tokens,
    slide: &DeckSlide,
    (i, current): (usize, bool),
    scale: DeckScale,
    (size, locale): (SizeClass, Locale),
) -> El {
    let mut card = col()
        .key(format!("slides-thumb-{i}"))
        .w(scale.points(SLIDE_WIDTH))
        .h(scale.points(SLIDE_HEIGHT))
        .a11y_hidden();
    for shape in &slide.shapes {
        let key = format!("slides-thumb-{i}-{}", shape.id.as_str());
        card = card.child(placed(t, key, &shape.kind, shape.frame, scale).child(words(
            t,
            shape,
            (size, locale),
            true,
        )));
    }
    let row_ref = RowRef(slide.id.as_str().to_owned());
    let rest = t.material.surface;
    let mut item = row()
        .key(format!("slides-film-{i}"))
        .gap(t.layout.space.xs)
        .padding(t.layout.space.xxs)
        .radius(t.layout.control_radius)
        .border(edge(t), rest)
        .child(typography::caption(t, size, (i + 1).to_string()).a11y_hidden())
        .child(surface(t, card, Elevation::Raised, Notch::Small))
        .on_press(move |s: &mut S| dispatch(s, &SlidesIntent::PickSlide(row_ref.clone())));
    if current {
        item = item
            .fill(t.colors.interaction_selected)
            .border(edge(t), focus::color(t));
    }
    item
}
