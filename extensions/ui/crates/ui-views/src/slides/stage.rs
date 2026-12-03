//! The deck view: the tool row on top, under it the filmstrip rail beside
//! the stage (above it on a phone), the slide a raised page at the largest
//! size the room holds, and under it a quiet strip of the slide's layout
//! and speaker notes.

use systemprompt_ui_components::empty_state::EmptyState;
use systemprompt_ui_components::locale::Catalogue;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::surface::{Elevation, Notch, content, shape as surface};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, ScrollSpec, col, row};

use super::filmstrip::filmstrip;
use super::geometry::{DeckScale, SLIDE_HEIGHT, SLIDE_WIDTH};
use super::model::{DeckSlide, SlideDeck};
use super::notes::about;
use super::shape::{ShapeAt, on_stage};
use super::words::{SlidesWords as W, of};
use super::{SLIDES_KEY, SlidesHost, SlidesRoom, SlidesState, tools};

// Why: overlays (the filmstrip's move menus) mount in the layer, the overlay
// the host places at its root.
pub fn slides_view<S: SlidesHost>(
    t: &Tokens,
    deck: &SlideDeck,
    state: &SlidesState,
    room: SlidesRoom,
    layer: &mut Vec<El>,
) -> El {
    let space = &t.layout.space;
    let page = col()
        .key(SLIDES_KEY)
        .role("region")
        .label(deck.name.clone())
        .w_full()
        .h_full()
        .min_h(space.none)
        .child(tools::bar::<S>(
            t,
            deck,
            state.more_open,
            (room.width, room.size),
            layer,
        ));
    let Some(slide) = deck.slide(state.current) else {
        let empty = EmptyState::new("slides-empty", W::Empty.text(deck.locale)).build(t);
        return content(t, page.child(empty));
    };
    let compact = room.size == SizeClass::Compact;
    let film = filmstrip::<S>(t, deck, state, room.size, layer);
    let strip = if compact {
        space.none
    } else {
        t.layout.sidebar_width
    };
    let rows = t.density.desktop.row.mul_add(4.0, room.size.bar_height(t));
    let scale = DeckScale::fit(
        space.md.mul_add(-2.0, room.width - strip),
        space.md.mul_add(-2.0, room.height - rows),
    );
    let seat = row()
        .key("slides-seat")
        .w_full()
        .center()
        .padding(space.md)
        .child(stage::<S>(t, deck, state, slide, (scale, room.size)));
    let work = col()
        .key("slides-desk")
        .grow(1.0)
        .min_h(space.none)
        .min_w(space.none)
        .scroll(ScrollSpec::default())
        .child(seat)
        .child(about(t, deck, slide, room.size));
    let main = if compact {
        col()
            .key("slides-main")
            .w_full()
            .grow(1.0)
            .min_h(space.none)
            .child(film)
            .child(work)
    } else {
        row()
            .key("slides-main")
            .w_full()
            .grow(1.0)
            .min_h(space.none)
            .child(film)
            .child(work)
    };
    content(t, page.child(main))
}

fn stage<S: SlidesHost>(
    t: &Tokens,
    deck: &SlideDeck,
    state: &SlidesState,
    slide: &DeckSlide,
    (scale, size): (DeckScale, SizeClass),
) -> El {
    let label = of(W::Stage, deck.locale, state.current + 1, deck.slides.len());
    let mut board = col()
        .key(format!("slides-stage-{}", slide.id.as_str()))
        .role("group")
        .label(label)
        .w(scale.points(SLIDE_WIDTH))
        .h(scale.points(SLIDE_HEIGHT));
    for shape in &slide.shapes {
        let frame = state
            .drag
            .as_ref()
            .filter(|d| d.shape == shape.id)
            .map_or(shape.frame, |d| d.live);
        // Why: a phone shows and presents a deck; shapes are framed and
        // typed into where a pointer and a keyboard are.
        let editable = deck.editable && size != SizeClass::Compact;
        let selected = state.selected.as_ref() == Some(&shape.id);
        let editing = state.editing.as_ref() == Some(&shape.id);
        // Why: only the grips of the one shape being framed snap to the
        // others, so no other shape gathers them.
        let guides = if selected && editable && !editing {
            slide
                .shapes
                .iter()
                .filter(|o| o.id != shape.id)
                .map(|o| o.frame)
                .collect()
        } else {
            Vec::new()
        };
        let at = ShapeAt {
            scale,
            size,
            locale: deck.locale,
            editable,
            selected,
            editing,
            frame,
            guides,
            peers: deck
                .peers
                .iter()
                .filter(|p| p.shape == shape.id)
                .map(|p| p.name.clone())
                .collect(),
        };
        board = board.child(on_stage::<S>(t, shape, &at, &state.text));
    }
    surface(t, board, Elevation::Raised, Notch::Small)
}
