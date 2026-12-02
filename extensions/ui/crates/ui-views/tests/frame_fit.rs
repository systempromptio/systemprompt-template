// The fit rule that shares a window between the sidebar, the conversation
// and the working pane: each rule in a table, then every invariant over a
// sweep of window widths.

use systemprompt_ui_views::frame::work::{
    CHAT_MIN, Fit, HAIRLINE, PANE_MAX, PANE_MIN, SIDEBAR_MAX, SIDEBAR_MIN, Shown, Side, SideWant,
    fit, pane_max,
};

const fn open(width: f32) -> SideWant {
    SideWant { open: true, width }
}

const fn closed(width: f32) -> SideWant {
    SideWant { open: false, width }
}

const SIDES: [Side; 2] = [Side::Sidebar, Side::Pane];

fn taken(fit: &Fit) -> f32 {
    fit.sidebar.taken() + fit.pane.taken()
}

#[test]
fn wanted_widths_clamp_to_their_ranges() {
    let cases = [
        (100.0, 100.0, SIDEBAR_MIN, PANE_MIN),
        (280.0, 400.0, 280.0, 400.0),
        (900.0, 900.0, SIDEBAR_MAX, PANE_MAX),
    ];
    for (sidebar, pane, want_sidebar, want_pane) in cases {
        let f = fit(2400.0, open(sidebar), open(pane), Side::Pane);
        assert_eq!(f.sidebar, Shown::Docked(want_sidebar), "{sidebar}");
        assert_eq!(f.pane, Shown::Docked(want_pane), "{pane}");
    }
}

#[test]
fn the_pane_is_at_most_half_the_window() {
    assert!((pane_max(1200.0) - 600.0).abs() < f32::EPSILON);
    assert!((pane_max(2400.0) - PANE_MAX).abs() < f32::EPSILON);
    assert!((pane_max(500.0) - PANE_MIN).abs() < f32::EPSILON);
    let f = fit(1300.0, closed(240.0), open(720.0), Side::Pane);
    assert_eq!(f.pane, Shown::Docked(650.0));
}

#[test]
fn chat_is_the_window_less_each_docked_side_and_its_hairline() {
    let f = fit(1600.0, open(240.0), open(400.0), Side::Pane);
    assert!((f.chat - 2.0f32.mul_add(-HAIRLINE, 1600.0 - 240.0 - 400.0)).abs() < f32::EPSILON);
    let f = fit(1600.0, closed(240.0), open(400.0), Side::Pane);
    assert!((f.chat - (1600.0 - 400.0 - HAIRLINE)).abs() < f32::EPSILON);
}

#[test]
fn a_closed_side_takes_no_width() {
    let f = fit(1000.0, closed(300.0), closed(500.0), Side::Pane);
    assert_eq!(f.sidebar, Shown::Closed);
    assert_eq!(f.pane, Shown::Closed);
    assert!((f.chat - 1000.0).abs() < f32::EPSILON);
}

#[test]
fn the_pane_shrinks_before_the_sidebar() {
    // 1102 less 300 and two hairlines leaves 320 for the pane at 480 chat.
    let f = fit(1102.0, open(300.0), open(500.0), Side::Pane);
    assert_eq!(f.sidebar, Shown::Docked(300.0));
    assert_eq!(f.pane, Shown::Docked(PANE_MIN));
    // At the pane's minimum the sidebar gives the rest.
    assert!(f.chat >= CHAT_MIN);
    let f = fit(1060.0, open(300.0), open(500.0), Side::Pane);
    assert_eq!(f.pane, Shown::Docked(PANE_MIN));
    assert_eq!(
        f.sidebar,
        Shown::Docked(2.0f32.mul_add(-HAIRLINE, 1060.0 - CHAT_MIN - PANE_MIN))
    );
    assert!((f.chat - CHAT_MIN).abs() < 0.01);
}

#[test]
fn the_side_opened_longest_ago_is_hidden_first() {
    let narrow = 900.0;
    let f = fit(narrow, open(240.0), open(400.0), Side::Pane);
    assert_eq!(f.sidebar, Shown::Hidden);
    assert!(matches!(f.pane, Shown::Docked(_)));
    let f = fit(narrow, open(240.0), open(400.0), Side::Sidebar);
    assert_eq!(f.pane, Shown::Hidden);
    assert_eq!(
        f.sidebar,
        Shown::Docked(240.0),
        "the kept side returns to its wanted width"
    );
}

#[test]
fn a_pane_that_still_does_not_fit_floats_over_the_chat() {
    let f = fit(700.0, open(240.0), open(400.0), Side::Pane);
    assert_eq!(f.sidebar, Shown::Hidden);
    assert_eq!(f.pane, Shown::Overlay(pane_max(700.0)));
    assert!((f.chat - 700.0).abs() < f32::EPSILON);
    let f = fit(700.0, closed(240.0), open(400.0), Side::Sidebar);
    assert!(matches!(f.pane, Shown::Overlay(_)));
}

#[test]
fn a_sidebar_that_still_does_not_fit_is_hidden() {
    let f = fit(600.0, open(240.0), closed(400.0), Side::Sidebar);
    assert_eq!(f.sidebar, Shown::Hidden);
    assert_eq!(f.pane, Shown::Closed);
    let f = fit(600.0, open(240.0), open(400.0), Side::Sidebar);
    assert_eq!(f.sidebar, Shown::Hidden);
    assert_eq!(f.pane, Shown::Hidden);
}

#[test]
fn hidden_is_not_closed() {
    let f = fit(900.0, open(240.0), open(400.0), Side::Pane);
    assert_eq!(
        f.sidebar,
        Shown::Hidden,
        "kept open, so widening brings it back"
    );
    let wide = fit(1400.0, open(240.0), open(400.0), Side::Pane);
    assert_eq!(wide.sidebar, Shown::Docked(240.0));
}

#[test]
fn the_sidebar_is_never_an_overlay() {
    for side in SIDES {
        for window in (0u16..=2400).step_by(8).map(f32::from) {
            let f = fit(window, open(300.0), open(500.0), side);
            assert!(!matches!(f.sidebar, Shown::Overlay(_)), "{window}");
        }
    }
}

#[test]
fn odd_inputs_do_not_panic() {
    for window in [f32::NAN, -10.0, 0.0, f32::INFINITY] {
        let f = fit(window, open(f32::NAN), open(-5.0), Side::Pane);
        assert!(!f.chat.is_nan());
    }
}

fn wants() -> Vec<(SideWant, SideWant, Side)> {
    let mut all = Vec::new();
    for sidebar in [
        open(SIDEBAR_MIN),
        open(280.0),
        open(SIDEBAR_MAX),
        closed(280.0),
    ] {
        for pane in [open(PANE_MIN), open(480.0), open(PANE_MAX), closed(480.0)] {
            for side in SIDES {
                all.push((sidebar, pane, side));
            }
        }
    }
    all
}

fn sweep() -> impl Iterator<Item = f32> {
    (480u16..=2400).step_by(8).map(f32::from)
}

#[test]
fn chat_never_falls_under_its_minimum() {
    for (sidebar, pane, side) in wants() {
        for window in sweep() {
            let f = fit(window, sidebar, pane, side);
            assert!(
                f.chat >= CHAT_MIN - 0.01,
                "{window} {sidebar:?} {pane:?}: {f:?}"
            );
            assert!((f.chat - (window - taken(&f))).abs() < 0.01);
        }
    }
}

// A side is hidden, or the pane floated, only when docking it at its
// minimum beside the other side as shown (docked or floated, at its
// minimum) would leave the chat too narrow.
#[test]
fn a_side_is_never_hidden_when_it_would_fit() {
    for (sidebar, pane, side) in wants() {
        for window in sweep() {
            let f = fit(window, sidebar, pane, side);
            let docked_min = |shown: Shown, min: f32| match shown {
                Shown::Docked(_) | Shown::Overlay(_) => min + HAIRLINE,
                _ => 0.0,
            };
            if matches!(f.sidebar, Shown::Hidden) {
                let rest = docked_min(f.pane, PANE_MIN);
                assert!(
                    window - rest - SIDEBAR_MIN - HAIRLINE < CHAT_MIN,
                    "{window}: {f:?}"
                );
            }
            if matches!(f.pane, Shown::Hidden | Shown::Overlay(_)) {
                let rest = docked_min(f.sidebar, SIDEBAR_MIN);
                assert!(
                    window - rest - PANE_MIN - HAIRLINE < CHAT_MIN,
                    "{window}: {f:?}"
                );
            }
        }
    }
}

#[test]
fn widening_never_hides_a_shown_side() {
    for (sidebar, pane, side) in wants() {
        let mut last: Option<Fit> = None;
        for window in sweep() {
            let f = fit(window, sidebar, pane, side);
            if let Some(before) = last {
                assert!(
                    !before.sidebar.is_shown() || f.sidebar.is_shown(),
                    "the sidebar went at {window}"
                );
                assert!(
                    !before.pane.is_shown() || f.pane.is_shown(),
                    "the pane went at {window}"
                );
                assert!(
                    !matches!(before.pane, Shown::Docked(_)) || matches!(f.pane, Shown::Docked(_)),
                    "the pane undocked at {window}"
                );
            }
            last = Some(f);
        }
    }
}

#[test]
fn an_open_side_is_closed_only_when_asked() {
    for (sidebar, pane, side) in wants() {
        for window in sweep() {
            let f = fit(window, sidebar, pane, side);
            assert_eq!(matches!(f.sidebar, Shown::Closed), !sidebar.open);
            assert_eq!(matches!(f.pane, Shown::Closed), !pane.open);
        }
    }
}
