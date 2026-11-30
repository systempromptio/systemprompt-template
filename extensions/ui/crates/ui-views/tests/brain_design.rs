// The Brain drawn to the one kit: filters are pressable chips with their
// counts, the page has one accent-filled action (the first waiting
// proposal's Accept, handed on while a decision is in flight), the empty
// state says how facts arrive and offers nothing to press, the one-key
// decisions draw as keycaps, Wide sets the queue and the facts side by
// side, and a fact's meta line is legible.

use systemprompt_harness::client::screen::brain::{Decision, Load};
use systemprompt_ui_views::brain::{fact_key, proposal_key};
use systemprompt_ui_views::components::theme::rune::Runtime;
use systemprompt_ui_views::frame::SizeClass;

use crate::brain_host::{BrainApp, card, view};
use crate::library_support::{BRAND, COMPACT, REGULAR, WIDE, find, has, matrix, run, tokens};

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
fn filters_are_pressable_chips_with_counts() {
    let rt = run(
        BrainApp::new(BRAND, false, SizeClass::Regular),
        view,
        REGULAR,
        false,
    );
    let on = find(&rt, "filter-confirmed");
    assert_eq!(on.role, "button");
    assert!(
        on.label.unwrap_or_default().contains('4'),
        "the count is read"
    );
    let pill = |key: &str| {
        let root = find(&rt, key).path;
        rt.elements()
            .into_iter()
            .find(|e| e.path.starts_with(&root) && e.key.as_deref() == Some("pill"))
            .map(|e| e.fill)
    };
    assert_ne!(
        pill("filter-confirmed"),
        pill("filter-stale"),
        "chosen fills"
    );
}

#[test]
fn the_page_has_one_accent_fill_and_hands_it_on_in_flight() {
    for (brand, dark) in matrix() {
        let accent = tokens(brand, dark).kit.c.bg_accent;
        let rt = run(
            BrainApp::new(brand, dark, SizeClass::Regular),
            view,
            REGULAR,
            dark,
        );
        assert_eq!(
            accent_buttons(&rt, accent),
            vec![format!("{}-a", proposal_key("p1"))],
            "{brand:?}"
        );
        let mut app = BrainApp::new(brand, dark, SizeClass::Regular);
        app.page.queue.pending = Some((card("p1"), Decision::Approve));
        let rt = run(app, view, REGULAR, dark);
        assert_eq!(
            accent_buttons(&rt, accent),
            vec![format!("{}-a", proposal_key("p2"))],
            "{brand:?}: the held card turns neutral"
        );
        assert!(
            has(&rt, "spinner"),
            "the pressed button carries the spinner"
        );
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
fn the_decision_keys_draw_as_keycaps() {
    let rt = run(
        BrainApp::new(BRAND, false, SizeClass::Regular),
        view,
        REGULAR,
        false,
    );
    let cap = find(&rt, "keys-A");
    let boxed = rt
        .elements()
        .into_iter()
        .any(|e| e.path.starts_with(&cap.path) && e.border_color.is_some() && e.rect[2] > 0.0);
    assert!(boxed, "A reads as a key");
    let rt = run(
        BrainApp::new(BRAND, false, SizeClass::Compact),
        view,
        COMPACT,
        false,
    );
    assert!(!has(&rt, "keys-A"), "a phone has no keys to teach");
}

#[test]
fn wide_sets_the_queue_beside_the_facts() {
    let rt = run(
        BrainApp::new(BRAND, false, SizeClass::Wide),
        view,
        WIDE,
        false,
    );
    let queue = find(&rt, "brain-queue-column").rect;
    let facts = find(&rt, "brain-facts-column").rect;
    assert!(queue[0] + queue[2] <= facts[0] + 0.5, "side by side");
    assert!((queue[1] - facts[1]).abs() < 0.5, "on one line");
    let rt = run(
        BrainApp::new(BRAND, false, SizeClass::Regular),
        view,
        REGULAR,
        false,
    );
    assert!(!has(&rt, "brain-columns"), "one column under Wide");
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
        assert!(sizes.iter().all(|s| *s >= floor), "{size:?}: {sizes:?}");
        let rule = rt
            .elements()
            .into_iter()
            .any(|e| e.path.starts_with(&root) && e.key.as_deref() == Some("selection-rule"));
        assert!(rule, "a selected fact carries the kit row's rule");
    }
}
