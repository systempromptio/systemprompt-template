use systemprompt_screens::brain::{Decision, Load};
use systemprompt_ui_views::brain::{
    BRAIN_KEY, BrainTab, FACTS_KEY, QUEUE_KEY, fact_key, proposal_key,
};
use systemprompt_ui_views::components::theme::rune::Runtime;
use systemprompt_ui_views::frame::SizeClass;

use crate::brain_host::{BrainApp, card, view};
use crate::views_support::{BRAND, COMPACT, REGULAR, WIDE, find, has, matrix, run, tokens};

// Why: the decision buttons wearing the accent fill anywhere in their box.
fn accent_buttons(
    rt: &Runtime<BrainApp>,
    accent: systemprompt_ui_views::components::theme::rune::Color,
) -> Vec<String> {
    let all = rt.elements();
    all.iter()
        .filter(|b| !b.exiting && b.role == "button")
        .filter(|b| {
            all.iter()
                .any(|e| e.path.starts_with(&b.path) && e.fill == accent && e.rect[2] > 0.0)
        })
        .filter_map(|b| b.key.clone())
        .collect()
}

#[test]
fn the_status_filter_is_one_counted_choice() {
    let rt = run(
        BrainApp::new(BRAND, false, SizeClass::Regular),
        view,
        REGULAR,
        false,
    );
    let on = find(&rt, "filter-confirmed");
    assert_eq!(on.role, "button");
    assert!(
        on.label
            .as_deref()
            .is_some_and(|l| l.starts_with("Confirmed")),
        "{:?}",
        on.label
    );
    let pill = |key: &str| {
        let root = find(&rt, key).path;
        rt.elements()
            .into_iter()
            .find(|e| e.path.starts_with(&root) && e.key.as_deref() == Some("pill"))
            .map(|e| e.fill)
    };
    assert_ne!(pill("filter-confirmed"), pill("filter-all"), "chosen fills");
}

#[test]
fn each_tab_has_at_most_one_primary_and_a_held_decision_says_so() {
    for (brand, dark) in matrix() {
        let accent = tokens(brand, dark).kit.c.bg_accent;
        for tab in BrainTab::ALL {
            let mut app = BrainApp::new(brand, dark, SizeClass::Regular);
            app.page.tab = tab;
            let rt = run(app, view, REGULAR, dark);
            let primaries = accent_buttons(&rt, accent);
            assert!(primaries.len() <= 1, "{brand:?} {tab:?}: {primaries:?}");
            if tab == BrainTab::Facts {
                assert_eq!(primaries, vec!["brain-add".to_owned()], "{brand:?}");
            }
            if tab == BrainTab::Review {
                assert!(primaries.is_empty(), "decisions stay quiet: {brand:?}");
            }
        }
        let mut app = BrainApp::new(brand, dark, SizeClass::Regular);
        app.page.tab = BrainTab::Review;
        app.page.queue.pending = Some((card("p1"), Decision::Approve));
        let rt = run(app, view, REGULAR, dark);
        let words: String = rt
            .elements()
            .into_iter()
            .filter_map(|e| e.text)
            .collect::<Vec<_>>()
            .join(" ");
        assert!(words.contains("Remembering"), "{brand:?}: {words}");
    }
}

#[test]
fn no_facts_says_how_they_arrive_and_offers_nothing() {
    let mut app = BrainApp::new(BRAND, false, SizeClass::Regular);
    app.page.facts = Load::Ready(Vec::new());
    app.page.queue.cards = Load::Ready(Vec::new());
    for chip in &mut app.page.filters {
        chip.on = false;
    }
    let rt = run(app, view, REGULAR, false);
    assert!(has(&rt, "brain-empty"));
    assert!(!has(&rt, "brain-open-instance"));
    let words: String = rt
        .elements()
        .into_iter()
        .filter_map(|e| e.text)
        .collect::<Vec<_>>()
        .join(" ");
    assert!(words.contains("memory proposal"), "{words}");
}

#[test]
fn the_decisions_are_labelled_buttons_with_no_keycaps() {
    for (size, window) in [(SizeClass::Regular, REGULAR), (SizeClass::Compact, COMPACT)] {
        let mut app = BrainApp::new(BRAND, false, size);
        app.page.tab = BrainTab::Review;
        let rt = run(app, view, window, false);
        assert!(has(&rt, &proposal_key("p1")));
        let accept = find(&rt, "accept");
        assert_eq!(accept.role, "button");
        assert_eq!(accept.label.as_deref(), Some("Accept"));
        assert!(!has(&rt, "keys-A"), "{size:?}: no keycap drawn");
    }
}

#[test]
fn the_queue_and_the_facts_sit_on_their_own_tabs() {
    for (size, window) in [(SizeClass::Wide, WIDE), (SizeClass::Regular, REGULAR)] {
        let rt = run(BrainApp::new(BRAND, false, size), view, window, false);
        assert!(has(&rt, FACTS_KEY), "{size:?}: the facts lead");
        assert!(!has(&rt, QUEUE_KEY), "{size:?}: the queue waits in Review");
        let mut app = BrainApp::new(BRAND, false, size);
        app.page.tab = BrainTab::Review;
        let rt = run(app, view, window, false);
        assert!(has(&rt, QUEUE_KEY), "{size:?}: Review holds the queue");
        assert!(!has(&rt, FACTS_KEY), "{size:?}");
    }
}

// Why: the working pane is 320 pt wide whatever the window's size class.
const PANE: (f32, f32) = (320.0, 800.0);
const INSPECTOR: f32 = 360.0;

#[test]
fn the_page_fits_the_working_pane() {
    for size in [SizeClass::Wide, SizeClass::Regular, SizeClass::Compact] {
        let window = if size.is_compact() {
            PANE
        } else {
            (PANE.0 + INSPECTOR, PANE.1)
        };
        let rt = run(BrainApp::new(BRAND, false, size), view, window, false);
        let page = find(&rt, BRAIN_KEY).rect;
        assert!(page[2] <= PANE.0 + 0.5, "{size:?}: page {page:?}");
        for key in [FACTS_KEY] {
            let r = find(&rt, key).rect;
            assert!(
                r[0] >= -0.5 && r[0] + r[2] <= PANE.0 + 0.5,
                "{size:?}: {key} {r:?}"
            );
        }
    }
}

#[test]
fn a_facts_meta_line_is_legible_and_its_row_is_the_kits() {
    let t = tokens(BRAND, false);
    for (size, window, floor) in [
        (SizeClass::Compact, COMPACT, 13.0),
        (SizeClass::Regular, REGULAR, 12.0),
    ] {
        let mut app = BrainApp::new(BRAND, false, size);
        app.page.selected = Some(card("f1"));
        let rt = run(app, view, window, false);
        let row = find(&rt, &fact_key("f1"));
        assert!(row.rect[3] + 0.5 >= t.layout.row_tall, "{size:?}");
        let root = row.path;
        let sizes: Vec<f32> = rt
            .elements()
            .into_iter()
            .filter(|e| e.path.starts_with(&root) && e.text.is_some())
            .filter_map(|e| e.text_style.map(|s| s.size))
            .collect();
        assert!(
            sizes.first().is_some_and(|s| *s >= floor),
            "{size:?}: the statement is legible: {sizes:?}"
        );
        assert_eq!(
            find(&rt, &fact_key("f1")).fill,
            t.colors.interaction_selected
        );
        let rule = rt
            .elements()
            .into_iter()
            .any(|e| e.path.starts_with(&root) && e.key.as_deref() == Some("selection-rule"));
        assert!(!rule, "a selected fact is its fill alone");
    }
}
