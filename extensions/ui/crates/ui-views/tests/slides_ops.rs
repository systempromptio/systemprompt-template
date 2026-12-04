// The deck's edits without a window: the smallest text change, a shape's
// paragraphs rewritten, a grip's move and resize kept on the slide, the snap
// to edges and centres, the scale, a picture's placing, and each intent's
// edits and requests against the fake replica.

use systemprompt_ui_views::frame::SizeClass;
use systemprompt_ui_views::slides::{
    DeckFrame, DeckScale, FrameHandle, MIN_SIDE, SLIDE_HEIGHT, SLIDE_WIDTH, SlideOp, SlidesIntent,
    SlidesRequest, dispatch, fitted_image, next_frame, paragraph_ops, snap, splice,
};
use systemprompt_ui_views::transcript::RowRef;

use crate::slides_host::{BOX, SlidesApp, id, para};
use crate::views_support::REGULAR;

fn app() -> SlidesApp {
    SlidesApp::new(SizeClass::Regular, REGULAR)
}

#[test]
fn splice_names_the_one_range_that_changed_in_characters() {
    assert_eq!(splice("abc", "abc"), None);
    assert_eq!(splice("abc", "abXc"), Some((2..2, "X".to_owned())));
    assert_eq!(splice("héllo", "hello"), Some((1..2, "e".to_owned())));
    assert_eq!(splice("aaa", "aa"), Some((2..3, String::new())));
    assert_eq!(splice("", "new"), Some((0..0, "new".to_owned())));
}

#[test]
fn a_shapes_text_becomes_the_smallest_paragraph_edits() {
    let old = vec![para("a", "One"), para("b", "Two"), para("c", "Three")];
    assert_eq!(
        paragraph_ops(&old, "One\nTwo\nThree"),
        Vec::<SlideOp>::new()
    );
    assert_eq!(
        paragraph_ops(&old, "One\nTwo!\nThree"),
        vec![SlideOp::ReplaceText {
            block: id("b"),
            range: 3..3,
            text: "!".to_owned()
        }]
    );
    assert_eq!(
        paragraph_ops(&old, "One\nTwo\nNew\nMore\nThree"),
        vec![
            SlideOp::InsertParagraphAfter {
                after: id("b"),
                text: "More".to_owned()
            },
            SlideOp::InsertParagraphAfter {
                after: id("b"),
                text: "New".to_owned()
            },
        ]
    );
    assert_eq!(
        paragraph_ops(&old, "One\nThree"),
        vec![SlideOp::DeleteParagraph { block: id("b") }]
    );
    assert_eq!(
        paragraph_ops(&old, "Zero\nOne\nTwo\nThree"),
        vec![
            SlideOp::ReplaceText {
                block: id("a"),
                range: 0..3,
                text: "Zero".to_owned()
            },
            SlideOp::InsertParagraphAfter {
                after: id("a"),
                text: "One".to_owned()
            },
        ]
    );
    assert_eq!(paragraph_ops(&[], "words"), Vec::<SlideOp>::new());
}

#[test]
fn a_grip_keeps_the_shape_on_the_slide_and_at_least_its_least_side() {
    let moved = next_frame(BOX, FrameHandle::Move, SLIDE_WIDTH, -SLIDE_HEIGHT);
    assert_eq!((moved.x, moved.y), (SLIDE_WIDTH - BOX.w, 0));
    assert_eq!((moved.w, moved.h), (BOX.w, BOX.h));
    let small = next_frame(BOX, FrameHandle::Resize, -SLIDE_WIDTH, -SLIDE_HEIGHT);
    assert_eq!((small.w, small.h), (MIN_SIDE, MIN_SIDE));
    let big = next_frame(BOX, FrameHandle::Resize, SLIDE_WIDTH, SLIDE_HEIGHT);
    assert_eq!((big.x + big.w, big.y + big.h), (SLIDE_WIDTH, SLIDE_HEIGHT));
}

#[test]
fn a_drag_snaps_to_the_slide_centre_and_the_other_shapes_edges() {
    let near_centre = DeckFrame {
        x: SLIDE_WIDTH / 2 - BOX.w / 2 + 900,
        ..BOX
    };
    assert_eq!(
        snap(near_centre, FrameHandle::Move, &[], 1_000).x,
        SLIDE_WIDTH / 2 - BOX.w / 2
    );
    assert_eq!(
        snap(near_centre, FrameHandle::Move, &[], 100).x,
        near_centre.x
    );
    let other = DeckFrame {
        x: 5_000_000,
        y: 0,
        w: 1_000_000,
        h: 1_000_000,
    };
    let beside = DeckFrame {
        x: 0,
        y: 3_000_000,
        w: 4_990_000,
        h: 500_000,
    };
    let pulled = snap(beside, FrameHandle::Resize, &[other], 20_000);
    assert_eq!(pulled.x + pulled.w, other.x);
}

#[test]
fn the_scale_fits_the_room_and_converts_both_ways() {
    let scale = DeckScale::fit(1_200.0, 10_000.0);
    assert!((scale.points(SLIDE_WIDTH) - 1_200.0).abs() < 0.5);
    assert_eq!(scale.units(scale.points(BOX.w)), BOX.w);
    assert_eq!(DeckScale::fit(0.0, 0.0).units(10.0), 0);
    let wide = fitted_image(4_000, 1_000);
    assert_eq!(wide.w, SLIDE_WIDTH / 2);
    assert_eq!(wide.x, (SLIDE_WIDTH - wide.w) / 2);
}

#[test]
fn the_slide_commands_send_their_edits_and_follow_the_new_slide() {
    let mut a = app();
    dispatch(&mut a, &SlidesIntent::AddSlide);
    assert!(matches!(&a.ops[0], SlideOp::InsertSlide { at: 1, title, .. } if title == "New slide"));
    let first = a.deck.slides[0].id.clone();
    assert!(
        matches!(&a.ops[0], SlideOp::InsertSlide { like: Some(like), .. } if *like == first),
        "the new slide takes the shown slide's layout"
    );
    assert_eq!(a.state.current(), 1);
    assert_eq!(a.deck.slides.len(), 4);
    dispatch(&mut a, &SlidesIntent::DuplicateSlide);
    assert_eq!(a.state.current(), 2);
    assert_eq!(a.deck.slides.len(), 5);
    dispatch(&mut a, &SlidesIntent::MoveSlideEarlier);
    assert_eq!(a.state.current(), 1);
    dispatch(&mut a, &SlidesIntent::DeleteSlide);
    assert_eq!(a.deck.slides.len(), 4);
    dispatch(&mut a, &SlidesIntent::LastSlide);
    dispatch(&mut a, &SlidesIntent::MoveSlideLater);
    assert_eq!(a.state.current(), 3, "the last slide moves no later");
    dispatch(&mut a, &SlidesIntent::FirstSlide);
    dispatch(&mut a, &SlidesIntent::AddTextBox);
    assert_eq!(a.deck.slides[0].shapes.len(), 3);
}

#[test]
fn the_last_slide_is_never_deleted_and_a_read_only_deck_takes_no_edit() {
    let mut a = app();
    a.deck.slides.truncate(1);
    dispatch(&mut a, &SlidesIntent::DeleteSlide);
    assert_eq!(a.ops, Vec::<SlideOp>::new());
    let mut r = app();
    r.deck.editable = false;
    for intent in [
        SlidesIntent::AddSlide,
        SlidesIntent::DeleteSlide,
        SlidesIntent::AddTextBox,
        SlidesIntent::AddImage,
    ] {
        dispatch(&mut r, &intent);
    }
    assert!(r.ops.is_empty() && r.requests.is_empty());
    dispatch(&mut r, &SlidesIntent::NextSlide);
    assert_eq!(r.state.current(), 1);
}

#[test]
fn a_picture_is_asked_of_the_platform_for_the_slide_shown() {
    let mut a = app();
    dispatch(&mut a, &SlidesIntent::NextSlide);
    dispatch(&mut a, &SlidesIntent::AddImage);
    assert_eq!(
        a.requests,
        vec![SlidesRequest::PickImage { slide: id("s2") }]
    );
}

#[test]
fn a_shape_is_selected_cycled_edited_and_deleted() {
    let mut a = app();
    dispatch(&mut a, &SlidesIntent::NextShape);
    assert_eq!(a.state.selected(), Some(&id("s1-title")));
    dispatch(&mut a, &SlidesIntent::NextShape);
    assert_eq!(a.state.selected(), Some(&id("s1-body")));
    dispatch(&mut a, &SlidesIntent::EditText);
    assert_eq!(a.state.editing(), Some(&id("s1-body")));
    dispatch(&mut a, &SlidesIntent::ClearSelection);
    assert_eq!(a.state.editing(), None);
    dispatch(
        &mut a,
        &SlidesIntent::SelectShape(RowRef("s1-title".to_owned())),
    );
    dispatch(&mut a, &SlidesIntent::DeleteShape);
    assert_eq!(
        a.ops,
        vec![SlideOp::DeleteShape {
            shape: id("s1-title")
        }]
    );
    assert_eq!(a.state.selected(), None);
    dispatch(&mut a, &SlidesIntent::PickSlide(RowRef("s2".to_owned())));
    dispatch(
        &mut a,
        &SlidesIntent::SelectShape(RowRef("s2-image".to_owned())),
    );
    dispatch(&mut a, &SlidesIntent::EditText);
    assert_eq!(a.state.editing(), None, "an image holds no text");
}

#[test]
fn an_empty_deck_does_not_present() {
    let mut a = app();
    a.deck.slides.clear();
    dispatch(&mut a, &SlidesIntent::Present);
    assert_eq!(a.state.presenting(), None);
    assert_eq!(a.requests, Vec::<SlidesRequest>::new());
}

#[test]
fn present_steps_through_the_deck_and_hands_the_window_back() {
    let mut a = app();
    dispatch(&mut a, &SlidesIntent::NextSlide);
    dispatch(&mut a, &SlidesIntent::Present);
    assert_eq!(a.state.presenting(), Some(1));
    for _ in 0..5 {
        dispatch(&mut a, &SlidesIntent::NextSlide);
    }
    assert_eq!(a.state.presenting(), Some(2));
    dispatch(&mut a, &SlidesIntent::FirstSlide);
    dispatch(&mut a, &SlidesIntent::PreviousSlide);
    assert_eq!(a.state.presenting(), Some(0));
    dispatch(&mut a, &SlidesIntent::AddSlide);
    assert!(a.ops.is_empty(), "presenting edits nothing");
    dispatch(&mut a, &SlidesIntent::ExitPresent);
    assert_eq!(a.state.presenting(), None);
    assert_eq!(a.state.current(), 0);
    assert_eq!(
        a.requests,
        vec![SlidesRequest::Present, SlidesRequest::ExitPresent]
    );
}

#[test]
fn a_grip_writes_its_frame_once_on_release_and_not_when_cancelled() {
    let mut a = app();
    a.state.grab(id("s1-body"), FrameHandle::Move, BOX);
    a.state.follow((10_000, 0), &[], 0);
    a.state.follow((20_000, 0), &[], 0);
    assert_eq!(a.state.drag().map(|d| d.live.x), Some(BOX.x + 20_000));
    let op = a.state.release(false);
    assert_eq!(
        op,
        Some(SlideOp::SetFrame {
            shape: id("s1-body"),
            frame: DeckFrame {
                x: BOX.x + 20_000,
                ..BOX
            }
        })
    );
    a.state.grab(id("s1-body"), FrameHandle::Move, BOX);
    a.state.follow((20_000, 0), &[], 0);
    assert_eq!(a.state.release(true), None);
    a.state.grab(id("s1-body"), FrameHandle::Move, BOX);
    assert_eq!(
        a.state.release(false),
        None,
        "a press that did not move writes nothing"
    );
}

#[test]
fn a_remote_change_reaches_the_open_text_and_a_vanished_slide_is_left() {
    let mut a = app();
    dispatch(
        &mut a,
        &SlidesIntent::SelectShape(RowRef("s1-body".to_owned())),
    );
    dispatch(&mut a, &SlidesIntent::EditText);
    a.deck.slides[0].shapes[1].paragraphs[0].text = "Agenda, revised".to_owned();
    a.state.remote(&a.deck);
    assert_eq!(a.state.typed(&a.deck), Vec::<SlideOp>::new());
    a.deck.slides.clear();
    a.state.remote(&a.deck);
    assert_eq!((a.state.current(), a.state.editing()), (0, None));
}
