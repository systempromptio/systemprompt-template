//! Tests for Present's full screen (`DynWork`'s test/drive/present.test.ts):
//! the window records each state asked of it.

use super::*;

struct Window {
    full: bool,
    asked: Vec<bool>,
}

impl Window {
    fn new(full: bool) -> Self {
        Self {
            full,
            asked: Vec::new(),
        }
    }

    fn ask(&mut self, ask: Option<bool>) {
        if let Some(full) = ask {
            self.asked.push(full);
            self.full = full;
        }
    }

    fn begin(&mut self) -> Present {
        let (present, ask) = Present::begin(self.full);
        self.ask(ask);
        present
    }
}

#[test]
fn takes_the_window_full_screen_while_held_and_back_when_let_go() {
    let mut window = Window::new(false);
    let mut present = window.begin();
    assert_eq!(window.asked, [true]);
    assert_eq!(present.observe(window.full), None);
    window.ask(present.end(PresentEnd::Released));
    assert_eq!(window.asked, [true, false]);
}

#[test]
fn escape_ends_it_and_other_keys_do_not() {
    let mut window = Window::new(false);
    let present = window.begin();
    assert_eq!(Present::key(PresentKey::Other), None);
    let why = Present::key(PresentKey::Escape).expect("Escape ends Present");
    window.ask(present.end(why));
    assert_eq!(window.asked, [true, false]);
}

#[test]
fn leaving_full_screen_another_way_ends_it_with_nothing_more_asked() {
    let mut window = Window::new(false);
    let mut present = window.begin();
    assert_eq!(present.observe(true), None);
    window.full = false;
    let why = present.observe(window.full).expect("left full screen");
    assert_eq!(why, PresentEnd::LeftElsewhere);
    window.ask(present.end(why));
    assert_eq!(window.asked, [true]);
}

#[test]
fn a_frame_before_the_system_confirms_full_screen_does_not_end_it() {
    let (mut present, ask) = Present::begin(false);
    assert_eq!(ask, Some(true));
    assert_eq!(present.observe(false), None);
}

#[test]
fn a_window_the_person_had_full_screen_stays_so() {
    let mut window = Window::new(true);
    let present = window.begin();
    window.ask(present.end(PresentEnd::Released));
    assert_eq!(window.asked, Vec::<bool>::new());
    assert!(window.full);
}

#[test]
fn a_window_that_closes_ends_it_with_nothing_more_asked() {
    let mut window = Window::new(false);
    let present = window.begin();
    window.ask(present.end(PresentEnd::Closed));
    assert_eq!(window.asked, [true]);
}
