// The Brain drawn to the one kit: filters are pressable chips with no raw
// counts, no decision button wears the accent, the empty state is one line
// that offers nothing to press, the one-key decisions are icon buttons with
// no keycaps drawn, Wide sets the queue and the facts side by side, and a
// fact's meta line is legible.

use systemprompt_screens::brain::{Decision, Load};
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
fn filters_are_pressable_chips_without_counts() {
    let rt = run(
        BrainApp::new(BRAND, false, SizeClass::Regular),
        view,
        REGULAR,
        false,
    );
    let on = find(&rt, "filter-confirmed");
    assert_eq!(on.role, "button");
    assert_eq!(
        on.label.as_deref(),
        Some("Confirmed"),
        "no count in the chip"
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
fn no_decision_wears_the_accent_and_a_held_one_says_so() {
    for (brand, dark) in matrix() {
        let accent = tokens(brand, dark).kit.c.bg_accent;
        let rt = run(
            BrainApp::new(brand, dark, SizeClass::Regular),
            view,
            REGULAR,
            dark,
        );
        assert!(accent_buttons(&rt, accent).is_empty(), "{brand:?}");
        let mut app = BrainApp::new(brand, dark, SizeClass::Regular);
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
fn the_decisions_are_icon_buttons_with_no_keycaps() {
    for (size, window) in [(SizeClass::Regular, REGULAR), (SizeClass::Compact, COMPACT)] {
        let rt = run(BrainApp::new(BRAND, false, size), view, window, false);
        let accept = find(&rt, &format!("{}-a", proposal_key("p1")));
        assert_eq!(accept.role, "button");
        assert_eq!(accept.label.as_deref(), Some("Accept"));
        assert!(!has(&rt, "keys-A"), "{size:?}: no keycap drawn");
    }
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
