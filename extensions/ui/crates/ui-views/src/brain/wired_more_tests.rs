//! The wired tabs in the pane at Compact, the recall detail's quiet lines and
//! folded sessions, and the Taxonomy tab's sections.

use systemprompt_screens::brain::Load;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_tour::probe::has;

use super::centre_tests::{drawn, drawn_at};
use super::wired_tests::{dispute, on, opened, overview, recalls};
use super::{BrainTab, Place, RecallFact, RecallOutcome, TopicInfo};
use crate::transcript::RowRef;

#[test]
fn every_tab_draws_in_the_pane_at_compact() {
    for tab in BrainTab::ALL {
        let mut shown = on(tab);
        shown.place = Place::Pane;
        shown.overview = Load::Ready(overview());
        shown.recalls = Load::Ready(recalls());
        shown.disputes = Load::Ready(vec![dispute()]);
        let rt = drawn_at(shown, SizeClass::Compact);
        assert!(
            has(&rt, &super::tab_key(tab)),
            "{tab:?} has no panel in the pane"
        );
    }
}

#[test]
fn a_given_fact_the_reader_cannot_see_is_one_quiet_line() {
    let mut shown = on(BrainTab::Activity);
    shown.recalls = Load::Ready(recalls());
    let mut open = opened();
    open.given.push(RecallFact {
        id: RowRef("gone".to_owned()),
        statement: String::new(),
        kind: String::new(),
        outcome: RecallOutcome::Unused,
    });
    shown.open_recall = Some((RowRef("r1".to_owned()), Load::Ready(open)));
    let rt = drawn(shown);
    assert!(has(&rt, "given-gone"));
    assert!(!has(&rt, "wrong-gone"), "nothing to dispute");
    assert!(has(&rt, "wrong-f9"));
}

#[test]
fn recalls_of_one_session_fold_until_one_is_opened() {
    let mut day = recalls();
    let mut second = day[0].recalls[0].clone();
    second.id = RowRef("r2".to_owned());
    day[0].recalls.push(second);
    let mut shown = on(BrainTab::Activity);
    shown.recalls = Load::Ready(day);
    let rt = drawn(shown.clone());
    assert!(has(&rt, "recall-group-r1"));
    assert!(!has(&rt, "recall-r2"));
    shown.open_recall = Some((RowRef("r2".to_owned()), Load::Loading));
    let rt = drawn(shown);
    assert!(!has(&rt, "recall-group-r1"));
    assert!(has(&rt, "recall-r1") && has(&rt, "recall-r2"));
}

#[test]
fn taxonomy_lists_kinds_topics_and_links() {
    let mut shown = on(BrainTab::Taxonomy);
    shown.overview = Load::Ready(overview());
    shown.topics = vec![TopicInfo {
        id: "billing".to_owned(),
        name: "Billing".to_owned(),
        description: "Invoices and terms".to_owned(),
    }];
    let rt = drawn(shown);
    for key in [
        "taxonomy-intro",
        "taxonomy-kinds",
        "taxonomy-topics",
        "taxonomy-topic-billing",
        "taxonomy-links",
    ] {
        assert!(has(&rt, key), "no {key}");
    }
}
