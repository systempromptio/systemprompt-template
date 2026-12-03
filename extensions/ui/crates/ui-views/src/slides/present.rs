//! Present: the deck full screen, one slide at a time, read from the deck
//! as it is now so an edit made while presenting shows on the next slide.
//! The arrows, Space, Page Up and Page Down step, Home and End jump, a press
//! advances, and Escape ends it; the host maps Present and its end to the
//! platform's full screen request.

use systemprompt_ui_components::icon_button::{IconButtonKind, IconButtonProps};
use systemprompt_ui_components::locale::Catalogue;
use systemprompt_ui_components::surface::{Elevation, Notch, content, shape as surface};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, Key, KeyEvent, col, row};
use systemprompt_ui_components::theme::rune_kit::glyphs as kit_glyphs;
use systemprompt_ui_components::typography;

use super::geometry::{DeckScale, SLIDE_HEIGHT, SLIDE_WIDTH};
use super::model::SlideDeck;
use super::shape::{placed, words};
use super::words::{SlidesWords as W, of};
use super::{PRESENT_KEY, SlidesHost, SlidesIntent, SlidesRoom, SlidesState, dispatch};

// Why: the presenter keys, as the web deck reads them.
fn presenter_key(key: &Key) -> Option<SlidesIntent> {
    match key {
        Key::Right | Key::Down | Key::PageDown => Some(SlidesIntent::NextSlide),
        Key::Text(typed) if typed == " " => Some(SlidesIntent::NextSlide),
        Key::Left | Key::Up | Key::PageUp => Some(SlidesIntent::PreviousSlide),
        Key::Home => Some(SlidesIntent::FirstSlide),
        Key::End => Some(SlidesIntent::LastSlide),
        Key::Escape => Some(SlidesIntent::ExitPresent),
        _ => None,
    }
}

pub fn slides_present<S: SlidesHost>(
    t: &Tokens,
    deck: &SlideDeck,
    state: &SlidesState,
    room: SlidesRoom,
) -> El {
    let s = &t.layout.space;
    let at = state.presenting().unwrap_or_else(|| state.current());
    let locale = deck.locale;
    let foot = t.density.desktop.bar + s.md;
    let scale = DeckScale::fit(s.md.mul_add(-2.0, room.width), room.height - foot);
    let mut card = col()
        .key(format!("slides-present-slide-{at}"))
        .w(scale.points(SLIDE_WIDTH))
        .h(scale.points(SLIDE_HEIGHT));
    if let Some(slide) = deck.slide(at) {
        for shape in &slide.shapes {
            let key = format!("present-{}", shape.id.as_str());
            card = card.child(placed(t, key, &shape.kind, shape.frame, scale).child(words(
                t,
                shape,
                (room.size, locale),
                false,
            )));
        }
    }
    let exit = IconButtonProps::new(
        "slides-present-exit",
        &kit_glyphs::CLOSE,
        W::ExitPresent.text(locale),
    )
    .kind(IconButtonKind::Ghost)
    .view(t, |s: &mut S| dispatch(s, &SlidesIntent::ExitPresent));
    let foot = row()
        .key("slides-present-foot")
        .w_full()
        .gap(s.sm)
        .center_y()
        .child(typography::caption(
            t,
            room.size,
            of(W::Position, locale, at + 1, deck.slides.len()),
        ))
        .child(row().grow(1.0))
        .child(exit);
    let page = surface(t, card, Elevation::Raised, Notch::Small);
    let dialog = col()
        .key(PRESENT_KEY)
        .role("dialog")
        .label(W::Deck.text(locale))
        .w_full()
        .h_full()
        .center()
        .gap(s.sm)
        .padding(s.md)
        .focusable(true)
        .autofocus()
        .modal(false, |s: &mut S| dispatch(s, &SlidesIntent::ExitPresent))
        .on_press(|s: &mut S| dispatch(s, &SlidesIntent::NextSlide))
        .on_key(|s: &mut S, ev: &KeyEvent, _| {
            presenter_key(&ev.key).is_some_and(|intent| {
                dispatch(s, &intent);
                true
            })
        })
        .child(page)
        .child(foot);
    content(t, dialog)
}
