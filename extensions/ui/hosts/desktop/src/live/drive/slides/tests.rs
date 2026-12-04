//! A deck joined to the collab transport: slides and shapes reach the
//! replica, Present takes the window and pictures go to it.

use systemprompt_drive::collab::LiveReplica;
use systemprompt_identifiers::DocumentEditSessionId;
use systemprompt_ui_views::components::locale::Locale;
use systemprompt_ui_views::editor::collab::{
    CollabAccess, CollabEffect, CollabEvent, CollabJoinAnswer, CollabMode, FLUSH_MS,
};
use systemprompt_ui_views::slides::{
    FrameHandle, SlideOp, SlidesAccess, SlidesHost, SlidesIntent, SlidesRequest, dispatch,
};

use super::{DeckDesk, DeckOut, DeckSeat, slides_access, slides_apply, slides_request, write};
use crate::live::platform_requests::{PlatformEffect, present};
use crate::live::{Effect, LiveApp, Start};

fn seed() -> Vec<u8> {
    let mut origin = LiveReplica::open(&[], 7).unwrap();
    origin.insert_slide(0, "Plan", "Points").unwrap();
    origin.take_update().unwrap();
    origin.snapshot().unwrap()
}

fn joined(snapshot: &[u8]) -> DeckDesk {
    let mut desk = DeckDesk::open("Deck".to_owned(), Locale::En, CollabMode::Edit, 3);
    desk.start(0).unwrap();
    let answer = CollabJoinAnswer {
        session: DocumentEditSessionId::generate(),
        seq: 0,
        level: CollabAccess::Edit,
    };
    desk.joined(0, snapshot.to_vec(), 11, answer).unwrap();
    desk
}

struct Window {
    app: LiveApp,
    deck: Option<DeckDesk>,
    outs: Vec<DeckOut>,
}

impl Window {
    fn over(snapshot: &[u8]) -> Self {
        let mut app = LiveApp::new(Start::default());
        app.take_effects();
        Self {
            app,
            deck: Some(joined(snapshot)),
            outs: Vec::new(),
        }
    }

    fn desk(&self) -> &DeckDesk {
        self.deck.as_ref().unwrap()
    }

    fn platform(&mut self) -> Vec<PlatformEffect> {
        self.app
            .take_effects()
            .into_iter()
            .filter_map(|e| match e {
                Effect::Platform(p) => Some(p),
                _ => None,
            })
            .collect()
    }

    fn push_after_flush(&mut self) -> Vec<u8> {
        let at = super::super::sheet::clock() + FLUSH_MS;
        let desk = self.deck.as_mut().unwrap();
        desk.hear(at, CollabEvent::Tick)
            .unwrap()
            .into_iter()
            .find_map(|o| match o {
                DeckOut::Collab(CollabEffect::Push { update, .. }) => Some(update),
                _ => None,
            })
            .unwrap()
    }
}

impl DeckSeat for Window {
    fn deck_seat(&mut self) -> &mut Option<DeckDesk> {
        &mut self.deck
    }

    fn deck_out(&mut self, out: DeckOut) {
        self.outs.push(out);
    }

    fn present(&mut self, on: bool) {
        present(&mut self.app, on);
    }
}

impl SlidesHost for Window {
    fn slides(&mut self) -> SlidesAccess<'_> {
        slides_access(self)
    }

    fn apply(&mut self, op: SlideOp) {
        slides_apply(self, &op);
    }

    fn request(&mut self, request: SlidesRequest) {
        slides_request(self, request);
    }
}

#[test]
fn an_added_slide_is_written_and_its_push_reaches_another_replica() {
    let snapshot = seed();
    let mut window = Window::over(&snapshot);
    assert!(window.desk().deck().editable);
    dispatch(&mut window, &SlidesIntent::AddSlide);
    assert_eq!(window.desk().deck().slides.len(), 2);
    assert_eq!(window.desk().state().current(), 1);
    let update = window.push_after_flush();
    let other = LiveReplica::open(&snapshot, 12).unwrap();
    other.apply_update(&update).unwrap();
    assert_eq!(other.read_deck().len(), 2);
}

#[test]
fn an_added_slide_takes_the_shown_slide_s_layout_and_only_its_title_and_body() {
    let snapshot = seed();
    let mut window = Window::over(&snapshot);
    dispatch(&mut window, &SlidesIntent::AddTextBox);
    dispatch(&mut window, &SlidesIntent::AddSlide);
    let held = window.desk().copy().replica().unwrap().read_deck();
    assert_eq!(held.len(), 2);
    assert!(held[0].layout.is_some());
    assert_eq!(held[1].layout, held[0].layout);
    let words: Vec<String> = held[1]
        .shapes
        .iter()
        .map(|s| {
            s.paragraphs
                .iter()
                .map(systemprompt_drive::collab::rich::LiveBlock::text)
                .collect::<Vec<_>>()
                .join("\n")
        })
        .collect();
    assert_eq!(words, ["New slide", "First point"]);
}

#[test]
fn a_moved_shape_lands_in_the_replica_once_released() {
    let snapshot = seed();
    let mut window = Window::over(&snapshot);
    let shape = window.desk().deck().slides[0].shapes[0].clone();
    let access = slides_access(&mut window);
    access
        .state
        .grab(shape.id.clone(), FrameHandle::Move, shape.frame);
    access.state.follow((100_000, 200_000), &[], 0);
    let op = access.state.release(false).unwrap();
    slides_apply(&mut window, &op);
    let moved = &window.desk().deck().slides[0].shapes[0];
    assert_eq!(moved.frame.x, shape.frame.x + 100_000);
    assert_eq!(moved.frame.y, shape.frame.y + 200_000);
    let held = window.desk().copy().replica().unwrap().read_deck();
    assert_eq!(held[0].shapes[0].frame.x, moved.frame.x);
}

#[test]
fn present_takes_the_window_full_screen_and_gives_it_back() {
    let snapshot = seed();
    let mut window = Window::over(&snapshot);
    dispatch(&mut window, &SlidesIntent::Present);
    assert_eq!(window.desk().state().presenting(), Some(0));
    assert!(window.app.platform.present.is_some());
    assert!(
        window
            .platform()
            .contains(&PlatformEffect::FullScreen(true))
    );
    dispatch(&mut window, &SlidesIntent::ExitPresent);
    assert_eq!(window.desk().state().presenting(), None);
    assert!(window.app.platform.present.is_none());
    assert!(
        window
            .platform()
            .contains(&PlatformEffect::FullScreen(false))
    );
}

#[test]
fn a_picture_asked_for_goes_to_the_window() {
    let snapshot = seed();
    let mut window = Window::over(&snapshot);
    dispatch(&mut window, &SlidesIntent::AddImage);
    let slide = window.desk().deck().slides[0].id.clone();
    assert_eq!(window.outs, vec![DeckOut::PickImage { slide }]);
}

#[test]
fn text_ops_rewrite_split_and_drop_paragraphs() {
    let mut replica = LiveReplica::open(&seed(), 12).unwrap();
    let body = replica.read_deck()[0].shapes[1].paragraphs[0].id.clone();
    let replace = SlideOp::ReplaceText {
        block: body.clone(),
        range: 0..6,
        text: "Aims".to_owned(),
    };
    write(&mut replica, &replace).unwrap();
    let after = SlideOp::InsertParagraphAfter {
        after: body.clone(),
        text: "More".to_owned(),
    };
    write(&mut replica, &after).unwrap();
    let texts = |r: &LiveReplica| -> Vec<String> {
        r.read_deck()[0].shapes[1]
            .paragraphs
            .iter()
            .map(systemprompt_drive::collab::rich::LiveBlock::text)
            .collect()
    };
    assert_eq!(texts(&replica), vec!["Aims".to_owned(), "More".to_owned()]);
    write(&mut replica, &SlideOp::DeleteParagraph { block: body }).unwrap();
    assert_eq!(texts(&replica), vec!["More".to_owned()]);
}
