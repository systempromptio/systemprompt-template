//! Every page state reaches its page from the hand-made reading, so no
//! picture silently falls back to the first-run gate.

use systemprompt_ui_desktop::live::{Page, work};
use systemprompt_ui_views::frame::work::DestinationView;

use super::{PICTURES, observed};

#[test]
fn every_page_is_reached_from_the_reading() {
    let o = observed().unwrap_or_else(|e| panic!("the reading: {e}"));
    for picture in PICTURES {
        if let Err(cause) = (picture.build)(&o) {
            panic!("{}: {cause}", picture.id);
        }
    }
}

#[test]
fn page_ids_are_distinct() {
    let mut ids: Vec<&str> = PICTURES.iter().map(|p| p.id).collect();
    let all = ids.len();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), all);
}

#[test]
fn the_signed_in_pages_pass_the_gate_and_the_sections_take_the_centre() {
    let o = observed().unwrap_or_else(|e| panic!("the reading: {e}"));
    for picture in PICTURES.iter().filter(|p| !p.id.starts_with("page-signin")) {
        let app = (picture.build)(&o).unwrap_or_else(|e| panic!("{}: {e}", picture.id));
        assert!(app.gate.is_none(), "{} shows the gate", picture.id);
    }
    let brain = super::sections::brain_pane(&o).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(brain.page, Page::Session);
    assert!(work::shows(&brain, DestinationView::Brain));
}
