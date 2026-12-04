use systemprompt_ui_components::button::control_fill;
use systemprompt_ui_components::indicators::ProgressBar;
use systemprompt_ui_components::tabs::TabsProps;
use systemprompt_ui_components::tabs::segmented::SegmentedProps;
use systemprompt_ui_components::theme::current;
use systemprompt_ui_components::theme::rune::{Cx, El, ElementInfo, Key, col};

use super::harness::{Harness, name, tokens};

const PANE: f32 = 320.0;
const SLACK: f32 = 0.5;
const LONG: &[&str] = &[
    "Vue d'ensemble",
    "Connaissances",
    "Graphe des relations",
    "Activité récente",
    "Révision en attente",
];

#[derive(Default)]
struct Pane {
    tab: usize,
    option: Option<usize>,
    caption: bool,
}

fn labels() -> Vec<String> {
    LONG.iter().map(|s| (*s).to_owned()).collect()
}

fn tabs_view(s: &Pane, cx: &mut Cx<Pane>) -> El {
    let t = tokens(cx);
    col().key("pane").w(PANE).child(
        TabsProps::new("sections", "Sections", labels())
            .selected(s.tab)
            .view(t, |s: &mut Pane, i| s.tab = i),
    )
}

fn compact_view(s: &Pane, cx: &mut Cx<Pane>) -> El {
    let t = tokens(cx);
    col().key("pane").w(PANE).child(
        TabsProps::new("sections", "Sections", labels())
            .selected(s.tab)
            .compact()
            .view(t, |s: &mut Pane, i| s.tab = i),
    )
}

fn segmented_view(s: &Pane, cx: &mut Cx<Pane>) -> El {
    let t = tokens(cx);
    col().key("pane").w(PANE).child(
        SegmentedProps::new("layout", "Layout", labels())
            .selected(s.option)
            .view(t, |s: &mut Pane, i| s.option = Some(i)),
    )
}

fn progress_view(s: &Pane, cx: &mut Cx<Pane>) -> El {
    let t = tokens(cx);
    let bar = ProgressBar::new("upload").fraction(0.5).label("Uploading");
    let bar = if s.caption { bar.caption() } else { bar };
    col()
        .key("pane")
        .w(PANE)
        .gap(t.layout.space.sm)
        .child(bar.build(t))
        .child(ProgressBar::new("pending").label("Waiting").build(t))
}

fn live(h: &Harness<Pane>) -> Vec<ElementInfo> {
    h.rt.elements().into_iter().filter(|e| !e.exiting).collect()
}

fn find(h: &Harness<Pane>, key: &str) -> ElementInfo {
    live(h)
        .into_iter()
        .find(|e| e.key.as_deref() == Some(key))
        .unwrap_or_else(|| panic!("no element {key}"))
}

fn assert_inside_pane(h: &Harness<Pane>, control: &str) {
    let pane = find(h, "pane");
    let root = find(h, control).path;
    let right = pane.rect[0] + pane.rect[2] + SLACK;
    for e in live(h)
        .iter()
        .filter(|e| e.path == root || e.path.starts_with(&format!("{root}/")))
    {
        assert!(
            e.rect[2] <= pane.rect[2] + SLACK,
            "{:?} is {}pt wide in a {}pt pane",
            e.key,
            e.rect[2],
            pane.rect[2]
        );
        if e.key.as_deref().is_some_and(|k| k.starts_with("segment")) {
            assert!(
                e.rect[0] + e.rect[2] <= right,
                "{:?} ends past the pane",
                e.key
            );
        }
    }
}

fn assert_no_label_cut(h: &Harness<Pane>, control: &str) {
    let root = find(h, control).path;
    for e in live(h)
        .iter()
        .filter(|e| e.path.starts_with(&format!("{root}/")) && e.key.as_deref() == Some("label"))
    {
        let natural = e.text_size.map_or(0.0, |s| s[0]);
        assert!(
            e.rect[2] + SLACK >= natural,
            "{:?} is {}pt wide for a {}pt label",
            e.text,
            e.rect[2],
            natural
        );
    }
}

fn assert_shown_in_strip(h: &Harness<Pane>, viewport: &str, key: &str) {
    let strip = find(h, viewport);
    let seg = find(h, key);
    assert!(
        seg.rect[0] + SLACK >= strip.rect[0]
            && seg.rect[0] + seg.rect[2] <= strip.rect[0] + strip.rect[2] + SLACK,
        "{key} at {:?} is outside the strip at {:?}",
        seg.rect,
        strip.rect
    );
}

#[test]
fn five_long_tabs_scroll_inside_a_320pt_pane_with_no_label_cut() {
    let views: [fn(&Pane, &mut Cx<Pane>) -> El; 2] = [tabs_view, compact_view];
    for view in views {
        for dark in [false, true] {
            let t = current().tokens(dark);
            let h = Harness::new(Pane::default(), view, dark);
            let pane = find(&h, "pane");
            let strip = find(&h, "sections-scroll");
            assert!(
                strip.rect[2] <= pane.rect[2] + SLACK,
                "the strip keeps to the pane"
            );
            assert_no_label_cut(&h, "sections");
            let chosen = find(&h, "segment0");
            assert_eq!(
                chosen.fill, t.colors.interaction_selected,
                "the one selection tint"
            );
            assert_ne!(find(&h, "segment1").fill, t.colors.interaction_selected);
        }
    }
}

#[test]
fn choosing_the_last_tab_brings_it_into_the_strip() {
    let mut h = Harness::new(Pane::default(), tabs_view, false);
    h.tab();
    h.press(Key::End);
    h.space();
    h.settle();
    assert_eq!(h.rt.state.tab, LONG.len() - 1);
    assert_shown_in_strip(&h, "sections-scroll", &format!("segment{}", LONG.len() - 1));
    assert_no_label_cut(&h, "sections");
}

#[test]
fn the_compact_strip_is_shorter_than_the_regular_one() {
    let regular = Harness::new(Pane::default(), tabs_view, false);
    let compact = Harness::new(Pane::default(), compact_view, false);
    assert!(find(&compact, "sections").rect[3] < find(&regular, "sections").rect[3]);
}

#[test]
fn five_long_options_scroll_inside_a_320pt_pane_with_no_label_cut() {
    let state = Pane {
        option: Some(2),
        ..Pane::default()
    };
    let h = Harness::new(state, segmented_view, false);
    assert!(find(&h, "layout-scroll").rect[2] <= find(&h, "pane").rect[2] + SLACK);
    assert_no_label_cut(&h, "layout");
}

#[test]
fn pressing_a_tab_selects_it_and_moves_focus_there() {
    let mut h = Harness::new(Pane::default(), tabs_view, false);
    h.click("segment1");
    assert_eq!(h.rt.state.tab, 1);
    assert!(h.focus_within("segment1"), "focus follows the press");
}

#[test]
fn a_progress_bar_is_a_quiet_track_with_the_primary_fill_and_no_caption() {
    for dark in [false, true] {
        let t = current().tokens(dark);
        let h = Harness::new(Pane::default(), progress_view, dark);
        assert_eq!(name(&h.node("upload")), "Uploading");
        assert!(!h.has_element("caption"), "the label is not drawn");
        assert!(h.busy("pending"));
        for e in live(&h)
            .iter()
            .filter(|e| e.key.as_deref() == Some("track"))
        {
            assert!(e.border_color.is_none(), "the track has no outline");
            assert_eq!(e.fill, control_fill(t));
        }
        for e in live(&h).iter().filter(|e| e.key.as_deref() == Some("fill")) {
            assert_eq!(e.fill, t.kit.c.bg_icon_button_contrast);
        }
        assert_inside_pane(&h, "upload");
    }
}

#[test]
fn a_captioned_progress_bar_draws_its_label() {
    let state = Pane {
        caption: true,
        ..Pane::default()
    };
    let h = Harness::new(state, progress_view, false);
    assert_eq!(find(&h, "caption").text.as_deref(), Some("Uploading"));
}
