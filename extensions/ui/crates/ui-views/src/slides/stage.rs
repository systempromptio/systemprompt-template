//! The deck view: the bar of slide commands, the filmstrip beside the stage
//! (above it on a phone), the slide shown at the largest size the room
//! holds with its shapes, and under it the slide's layout, the hint and the
//! speaker notes.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps, ButtonSize, fit};
use systemprompt_ui_components::empty_state::EmptyState;
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::surface::{Elevation, Notch, shape as surface};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, ScrollSpec, col, row};
use systemprompt_ui_components::typography;

use super::filmstrip::filmstrip;
use super::geometry::{DeckScale, SLIDE_HEIGHT, SLIDE_WIDTH};
use super::model::{DeckLayout, DeckSlide, SlideDeck};
use super::shape::{ShapeAt, on_stage};
use super::words::{SlidesWords as W, of, one};
use super::{SLIDES_KEY, SlidesHost, SlidesIntent, SlidesRoom, SlidesState, dispatch};
use crate::look::control_height;

// Why: overlays (the filmstrip's move menus) mount in `layer`, the overlay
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
        .gap(space.sm)
        .child(bar::<S>(t, deck, room.size));
    let Some(slide) = deck.slide(state.current) else {
        return page.child(EmptyState::new("slides-empty", W::Empty.text(deck.locale)).build(t));
    };
    let compact = room.size == SizeClass::Compact;
    let film = filmstrip::<S>(t, deck, state, room.size, layer);
    let strip = if compact {
        space.none
    } else {
        t.layout.sidebar_width + space.md
    };
    let rows = t.density.desktop.row.mul_add(4.0, t.density.desktop.bar);
    let scale = DeckScale::fit(
        space.md.mul_add(-2.0, room.width - strip),
        room.height - rows,
    );
    let work = col()
        .key("slides-desk")
        .grow(1.0)
        .min_h(space.none)
        .gap(space.sm)
        .scroll(ScrollSpec::default())
        .child(stage::<S>(t, deck, state, slide, (scale, room.size)))
        .child(about(t, deck, slide, room.size));
    let main = if compact {
        col()
            .key("slides-main")
            .w_full()
            .grow(1.0)
            .gap(space.sm)
            .child(film)
            .child(work)
    } else {
        row()
            .key("slides-main")
            .w_full()
            .grow(1.0)
            .min_h(space.none)
            .gap(space.md)
            .child(film)
            .child(work)
    };
    page.child(main)
}

fn command(key: &str, word: W, (locale, kind): (Locale, ButtonKind)) -> ButtonProps {
    ButtonProps::new(format!("slides-{key}"), word.text(locale))
        .kind(kind)
        .size(ButtonSize::Small)
}

fn bar<S: SlidesHost>(t: &Tokens, deck: &SlideDeck, size: SizeClass) -> El {
    let locale = deck.locale;
    let mut bar = row()
        .key("slides-bar")
        .role("toolbar")
        .label(W::Bar.text(locale))
        .w_full()
        .gap(t.layout.space.xs)
        .center_y();
    let ghost = (locale, ButtonKind::Ghost);
    if deck.editable {
        let single = deck.slides.len() <= 1;
        let none = deck.slides.is_empty();
        for (key, word, intent, off) in [
            ("add", W::AddSlide, SlidesIntent::AddSlide, false),
            (
                "duplicate",
                W::Duplicate,
                SlidesIntent::DuplicateSlide,
                none,
            ),
            ("delete", W::Delete, SlidesIntent::DeleteSlide, single),
            ("text", W::AddText, SlidesIntent::AddTextBox, none),
            ("image", W::AddImage, SlidesIntent::AddImage, none),
        ] {
            let button = command(key, word, ghost).disabled(off);
            bar = bar.child(fit(
                size,
                button
                    .view(t, move |s: &mut S| dispatch(s, &intent))
                    .min_h(control_height(t, size)),
            ));
        }
    } else {
        bar = bar.child(typography::caption(t, size, W::ReadOnly.text(locale)).wrap());
    }
    let present = command("present", W::Present, (locale, ButtonKind::Primary))
        .disabled(deck.slides.is_empty());
    bar.child(row().grow(1.0)).child(fit(
        size,
        present
            .view(t, |s: &mut S| dispatch(s, &SlidesIntent::Present))
            .min_h(control_height(t, size)),
    ))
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

pub(super) const fn layout_word(layout: &DeckLayout) -> Option<W> {
    match layout {
        DeckLayout::TitleAndContent => Some(W::LayoutTitleAndContent),
        DeckLayout::Title => Some(W::LayoutTitle),
        DeckLayout::Blank => Some(W::LayoutBlank),
        DeckLayout::Other(_) => None,
    }
}

fn about(t: &Tokens, deck: &SlideDeck, slide: &DeckSlide, size: SizeClass) -> El {
    let locale = deck.locale;
    let name = match &slide.layout {
        DeckLayout::Other(name) => name.clone(),
        known => layout_word(known).map_or_else(String::new, |w| w.text(locale).to_owned()),
    };
    let mut notes = col()
        .key("slides-notes")
        .role("region")
        .label(W::Notes.text(locale))
        .w_full()
        .gap(t.layout.space.xxs)
        .child(typography::item_title(t, size, W::Notes.text(locale)));
    if slide.notes.is_empty() {
        notes = notes.child(typography::caption(t, size, W::NoNotes.text(locale)));
    }
    for line in &slide.notes {
        notes = notes.child(typography::body(t, size, line.clone()).wrap());
    }
    let mut about = col()
        .key("slides-about")
        .w_full()
        .gap(t.layout.space.xs)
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
