// The Brain page in each of its states at every size, brand and scheme:
// availability (off, not enabled with how to enable, checking), the facts'
// loading, empty, failed, offline, stale, denied and partial states, and a
// decision in flight and refused.

use systemprompt_screens::brain::{Availability, BrainFailure, Decision, DecisionOutcome, Load};
use systemprompt_screens::states::{ScreenState, ScreenStates};
use systemprompt_ui_views::brain::{
    BRAIN_KEY, BrainLink, BrainPage, QUEUE_KEY, fact_key, proposal_key,
};
use systemprompt_ui_views::frame::SizeClass;

use crate::brain_host::{BrainApp, card, view};
use crate::library_support::{
    BRAND, REGULAR, assert_state, assert_still, find, fixture, has, matrix, run, sizes,
};

fn pages() -> Vec<(&'static str, BrainPage)> {
    let ready = fixture::brain(Load::Ready(fixture::facts()));
    let with = |f: fn(&mut BrainPage)| {
        let mut page = ready.clone();
        f(&mut page);
        page
    };
    vec![
        (
            "brain-loading",
            with(|p| p.availability = Availability::Checking),
        ),
        (
            "brain-off",
            with(|p| p.availability = Availability::Withheld),
        ),
        (
            "brain-off",
            with(|p| p.availability = Availability::Detached),
        ),
        (
            "brain-off",
            with(|p| p.availability = Availability::Disabled),
        ),
        ("brain-loading", with(|p| p.facts = Load::Loading)),
        (
            "brain-empty",
            with(|p| {
                p.facts = Load::Ready(Vec::new());
                p.queue.cards = Load::Ready(Vec::new());
            }),
        ),
        (
            "brain-retry",
            with(|p| p.facts = Load::Failed(BrainFailure::Unreachable)),
        ),
        (
            "brain-retry",
            with(|p| {
                p.facts = Load::Failed(BrainFailure::Unreachable);
                p.link = BrainLink::Offline { saved: None };
            }),
        ),
        (
            "brain-offline",
            with(|p| {
                p.link = BrainLink::Offline {
                    saved: Some("today at 08:40".to_owned()),
                }
            }),
        ),
        (
            "brain-ask",
            with(|p| p.facts = Load::Failed(BrainFailure::Forbidden)),
        ),
        ("brain-more", with(|p| p.more = true)),
        (QUEUE_KEY, ready.clone()),
        (
            "refused",
            with(|p| {
                p.queue.outcome = Some((
                    card("p1"),
                    DecisionOutcome::Failed(Decision::Approve, BrainFailure::Conflict),
                ));
            }),
        ),
    ]
}

#[test]
fn every_core_screen_state_has_a_drawn_cell() {
    let covered: Vec<ScreenState> = pages().iter().map(|(_, p)| p.screen_state()).collect();
    assert!(BrainPage::missing_cells(&covered).is_empty(), "{covered:?}");
}

#[test]
fn every_state_draws_at_every_size_brand_and_scheme() {
    for (brand, dark) in matrix() {
        for (size, window) in sizes() {
            for (key, page) in pages() {
                let mut app = BrainApp::new(brand, dark, size);
                app.page = page;
                let rt = run(app, view, window, dark);
                assert_still(&rt);
                assert_state(&rt, size);
                assert_eq!(find(&rt, BRAIN_KEY).role, "region");
                assert!(has(&rt, key), "{key} at {size:?}");
            }
        }
    }
}

#[test]
fn not_admitted_says_why_in_one_line() {
    let mut app = BrainApp::new(BRAND, false, SizeClass::Regular);
    app.page.availability = Availability::Withheld;
    let rt = run(app, view, REGULAR, false);
    assert!(has(&rt, "brain-off") && !has(&rt, "brain-open-instance"));
    let words: String = rt
        .elements()
        .into_iter()
        .filter_map(|e| e.text)
        .collect::<Vec<_>>()
        .join(" ");
    assert!(
        words.contains("does not admit the Brain") && words.contains("administrator"),
        "{words}"
    );
}

#[test]
fn turned_off_says_why_and_what_to_do() {
    let mut app = BrainApp::new(BRAND, false, SizeClass::Regular);
    app.page.availability = Availability::Disabled;
    let rt = run(app, view, REGULAR, false);
    assert!(has(&rt, "brain-off"));
    let words: String = rt
        .elements()
        .into_iter()
        .filter_map(|e| e.text)
        .collect::<Vec<_>>()
        .join(" ");
    assert!(
        words.contains("turned off") && words.contains("brain.enabled"),
        "{words}"
    );
}

#[test]
fn the_skeleton_stands_where_the_facts_land() {
    for (brand, dark) in matrix() {
        for (size, window) in sizes() {
            let mut app = BrainApp::new(brand, dark, size);
            app.page.facts = Load::Loading;
            app.page.queue.cards = Load::Ready(Vec::new());
            let loading = run(app, view, window, dark);
            let mut app = BrainApp::new(brand, dark, size);
            app.page.queue.cards = Load::Ready(Vec::new());
            let ready = run(app, view, window, dark);
            let placeholder = find(&loading, "brain-loading-row-0").rect;
            let first = find(&ready, &fact_key("f1")).rect;
            assert!(
                (placeholder[1] - first[1]).abs() < 0.5,
                "{size:?}: no shift on arrival"
            );
        }
    }
}

#[test]
fn a_card_in_flight_holds_its_decision_and_a_refusal_says_why() {
    let mut app = BrainApp::new(BRAND, false, SizeClass::Regular);
    app.page.queue.pending = Some((card("p1"), Decision::Approve));
    let rt = run(app, view, REGULAR, false);
    let held = find(&rt, &proposal_key("p1"));
    assert!(held.description.is_some());
    assert!(
        has(&rt, &format!("{}-r", proposal_key("p1"))),
        "both choices stay in place, held"
    );
    let mut app = BrainApp::new(BRAND, false, SizeClass::Regular);
    app.page.queue.outcome = Some((
        card("p1"),
        DecisionOutcome::Failed(Decision::Approve, BrainFailure::Conflict),
    ));
    let rt = run(app, view, REGULAR, false);
    assert!(
        has(&rt, &format!("{}-a", proposal_key("p1"))),
        "both choices are back"
    );
    let result = find(&rt, "queue-result");
    assert_eq!(result.role, "status");
    assert!(
        result
            .label
            .unwrap_or_default()
            .contains("changed meanwhile")
    );
}
