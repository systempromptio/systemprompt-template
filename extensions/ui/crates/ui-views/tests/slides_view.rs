// The deck view drawn: the bar, the filmstrip, the stage and its shapes at
// every size, brand and scheme, labelled and still; a press selecting a
// shape and a second opening its text, typing written as paragraph edits,
// a grip dragged into a frame, the filmstrip's reorder, Present and its
// keys, and every intent bound in every language.

use systemprompt_ui_views::components::locale::Locale;
use systemprompt_ui_views::components::theme::rune::motion_gate::Run;
use systemprompt_ui_views::components::theme::rune::{Key, KeyEvent, Mods, Runtime};
use systemprompt_ui_views::frame::SizeClass;
use systemprompt_ui_views::slides::{
    PRESENT_KEY, SLIDES_KEY, SlideOp, SlidesIntent, SlidesRequest, dispatch, slides_bindings,
};
use systemprompt_ui_views::transcript::RowRef;

use crate::slides_host::{SlidesApp, id, view};
use crate::views_support::{
    REGULAR, assert_state, assert_still, find, focused, has, matrix, read, run, settle, sizes,
};

fn open(app: SlidesApp) -> Runtime<SlidesApp> {
    run(app, view, app_size(), false)
}

const fn app_size() -> (f32, f32) {
    REGULAR
}

fn regular() -> SlidesApp {
    SlidesApp::new(SizeClass::Regular, REGULAR)
}

fn tap(rt: &mut Runtime<SlidesApp>, key: &str) {
    Run::tap(rt, key);
    rt.frame(0.0);
}

fn key(rt: &mut Runtime<SlidesApp>, key: Key) {
    rt.key(KeyEvent {
        key,
        mods: Mods::default(),
    });
    rt.frame(0.0);
}

fn ops(rt: &mut Runtime<SlidesApp>) -> Vec<SlideOp> {
    read(rt, |a| a.ops.clone())
}

#[test]
fn the_deck_draws_at_every_size_brand_and_scheme() {
    for (size, room) in sizes() {
        for (brand, dark) in matrix() {
            let mut app = SlidesApp::new(size, room);
            app.brand = brand;
            app.dark = dark;
            let mut rt = run(app, view, room, dark);
            for key in [
                SLIDES_KEY,
                "slides-bar",
                "slides-filmstrip",
                "slides-stage-s1",
                "shape-s1-title",
                "slides-notes",
            ] {
                assert!(has(&rt, key), "{key} at {size:?} {brand:?} dark {dark}");
            }
            assert_state(&rt, size);
            assert_still(&rt);
            rt.update(|a, _| dispatch(a, &SlidesIntent::NextSlide));
            rt.frame(0.0);
            assert!(has(&rt, "shape-s2-image") && has(&rt, "shape-s2-rect"));
        }
    }
}

#[test]
fn a_narrow_bar_moves_its_secondary_tools_into_more_and_choosing_one_closes_it() {
    // Why: five tools with Present beside them; at this width the shapes
    // and Duplicate leave the row and Add, Delete and More stay.
    let room = (240.0, 800.0);
    let mut rt = run(SlidesApp::new(SizeClass::Compact, room), view, room, false);
    assert!(has(&rt, "slides-add") && has(&rt, "slides-present"));
    assert!(
        !has(&rt, "slides-duplicate"),
        "a secondary tool left the row"
    );
    assert!(has(&rt, "slides-bar-more"));
    tap(&mut rt, "slides-bar-more");
    assert!(has(&rt, "slides-duplicate"), "the menu is open");
    tap(&mut rt, "slides-duplicate");
    assert!(matches!(
        ops(&mut rt).first(),
        Some(SlideOp::DuplicateSlide { .. })
    ));
    assert!(
        !has(&rt, "slides-duplicate"),
        "choosing a tool closes the menu"
    );
}

#[test]
fn an_empty_or_read_only_deck_says_so() {
    let mut empty = regular();
    empty.deck.slides.clear();
    let rt = open(empty);
    assert!(has(&rt, "slides-empty"));
    let mut viewer = regular();
    viewer.deck.editable = false;
    let rt = open(viewer);
    assert!(!has(&rt, "slides-add") && has(&rt, "slides-present"));
}

#[test]
fn the_bar_adds_a_slide_and_the_filmstrip_picks_one() {
    let mut rt = open(regular());
    tap(&mut rt, "slides-add");
    assert!(matches!(
        ops(&mut rt).first(),
        Some(SlideOp::InsertSlide { at: 1, .. })
    ));
    assert!(has(&rt, "slides-film-3"));
    tap(&mut rt, "slides-film-0");
    assert_eq!(read(&mut rt, |a| a.state.current()), 0);
}

#[test]
fn a_press_selects_a_shape_and_a_second_opens_its_text_for_typing() {
    let mut rt = open(regular());
    tap(&mut rt, "shape-s1-body");
    assert_eq!(
        read(&mut rt, |a| a.state.selected().cloned()),
        Some(id("s1-body"))
    );
    assert!(has(&rt, "shape-s1-body-move") && has(&rt, "shape-s1-body-resize"));
    tap(&mut rt, "shape-s1-body");
    assert!(has(&rt, "shape-s1-body-text"));
    key(&mut rt, Key::End);
    key(&mut rt, Key::Text("!".to_owned()));
    assert!(read(&mut rt, |a| a.deck.slides[0].shapes[1].paragraphs[0]
        .text
        == "Agenda!"));
    key(&mut rt, Key::Escape);
    assert!(!has(&rt, "shape-s1-body-text"));
}

#[test]
fn a_dragged_grip_writes_the_shapes_new_frame_once() {
    let mut rt = open(regular());
    tap(&mut rt, "shape-s1-body");
    let e = find(&rt, "shape-s1-body-move");
    let (x, y) = (e.rect[0] + e.rect[2] / 2.0, e.rect[1] + e.rect[3] / 2.0);
    rt.pointer_down(x, y);
    rt.frame(1.0 / 60.0);
    for step in 1..=4 {
        rt.pointer_move((step as f32).mul_add(10.0, x), y);
        rt.frame(1.0 / 60.0);
    }
    rt.pointer_up(x + 40.0, y);
    rt.frame(1.0 / 60.0);
    let sent = ops(&mut rt);
    assert_eq!(sent.len(), 1, "{sent:?}");
    assert!(
        matches!(&sent[0], SlideOp::SetFrame { shape, frame } if shape == &id("s1-body") && frame.x > 838_200)
    );
}

#[test]
fn present_takes_the_keys_and_hands_the_window_back() {
    let mut rt = open(regular());
    tap(&mut rt, "slides-present");
    assert!(has(&rt, PRESENT_KEY));
    key(&mut rt, Key::Right);
    key(&mut rt, Key::Text(" ".to_owned()));
    assert_eq!(read(&mut rt, |a| a.state.presenting()), Some(2));
    key(&mut rt, Key::Home);
    assert_eq!(read(&mut rt, |a| a.state.presenting()), Some(0));
    key(&mut rt, Key::Escape);
    settle(&mut rt);
    assert!(!has(&rt, PRESENT_KEY));
    assert_eq!(
        read(&mut rt, |a| a.requests.clone()),
        vec![SlidesRequest::Present, SlidesRequest::ExitPresent]
    );
}

#[test]
fn the_filmstrip_reorders_with_alt_and_an_arrow() {
    let mut rt = open(regular());
    rt.update(|a, _| dispatch(a, &SlidesIntent::PickSlide(RowRef("s2".to_owned()))));
    rt.frame(0.0);
    for _ in 0..60 {
        if focused(&rt).as_deref() == Some("slides-film-item-s2") {
            break;
        }
        key(&mut rt, Key::Tab);
    }
    rt.key(KeyEvent {
        key: Key::Up,
        mods: Mods {
            alt: true,
            ..Mods::default()
        },
    });
    rt.frame(0.0);
    assert_eq!(
        ops(&mut rt),
        vec![SlideOp::MoveSlide {
            slide: id("s2"),
            to: 0
        }]
    );
    assert_eq!(read(&mut rt, |a| a.state.current()), 0);
}

#[test]
fn every_intent_is_bound_in_every_language() {
    for locale in Locale::ALL {
        let bindings = slides_bindings(locale);
        assert!(bindings.len() >= 19, "{locale:?}");
    }
}
