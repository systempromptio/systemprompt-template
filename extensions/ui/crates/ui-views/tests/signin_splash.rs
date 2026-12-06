// The signed-out splash at Regular and Wide: the brand panel beside the
// step's column, its still glow behind the wordmark, the Surfaces figure
// (the one moment that loops where the signature moments run, drawn still
// elsewhere), the actions as wide as their labels, and the caption band
// clear of the caption buttons.

use systemprompt_ui_views::components::environment::{self, Environment};
use systemprompt_ui_views::components::theme::rune::Runtime;
use systemprompt_ui_views::frame::SizeClass;
use systemprompt_ui_views::signin::{
    AMBIENT_WASH_KEY, COLUMN_KEY, Insets, SIGNIN_KEY, STILL_WASH_KEY, SignInStage,
};

use crate::signin_host::{SignInHost, view};
use crate::views_support::{BRAND, REGULAR, WIDE, find, has, matrix, run, settle};

#[test]
fn the_brand_panel_leads_and_the_column_sits_beside_it() {
    for (brand, dark) in matrix() {
        for (size, window) in [(SizeClass::Regular, REGULAR), (SizeClass::Wide, WIDE)] {
            let mut rt = run(SignInHost::new(brand, dark, size), view, window, dark);
            settle(&mut rt);
            let panel = find(&rt, "signin-brand").rect;
            let share = panel[2] / window.0;
            assert!((0.34..=0.38).contains(&share), "the panel takes {share}");
            assert!(panel[0].abs() < 0.5, "the panel leads: {panel:?}");
            let column = find(&rt, COLUMN_KEY).rect;
            assert!(
                column[0] >= panel[0] + panel[2],
                "{column:?} beside {panel:?}"
            );
            // Why: the figure is a fixed size, held only where the panel
            // is wider than it, at Wide.
            let mut keys = vec!["signin-mark", "pitch-head", "brand-foot"];
            if size.is_wide() {
                keys.push(AMBIENT_WASH_KEY);
            } else {
                assert!(!has(&rt, AMBIENT_WASH_KEY), "the figure draws at Regular");
            }
            for key in keys {
                let at = find(&rt, key).rect;
                assert!(
                    at[0] + at[2] <= panel[0] + panel[2] + 0.5,
                    "{key} leaves the panel"
                );
            }
        }
    }
}

fn looping<S: 'static>(rt: &Runtime<S>) -> Vec<String> {
    rt.elements()
        .into_iter()
        .filter(|e| !e.exiting && e.loop_phase.is_some())
        // Why: the opening's pieces play their build once and stop; they
        // are a sequence, not a loop.
        .filter(|e| {
            !e.key
                .as_deref()
                .is_some_and(|k| k.starts_with("signin-mark-"))
        })
        .filter_map(|e| e.key)
        .collect()
}

#[test]
fn with_effects_off_the_figure_is_still_and_nothing_loops() {
    environment::set(Environment::default());
    let mut rt = run(
        SignInHost::new(BRAND, false, SizeClass::Wide),
        view,
        WIDE,
        false,
    );
    settle(&mut rt);
    assert!(
        has(&rt, STILL_WASH_KEY),
        "the glow behind the wordmark draws"
    );
    assert!(has(&rt, AMBIENT_WASH_KEY), "the figure draws, still");
    assert!(looping(&rt).is_empty(), "{:?} loops", looping(&rt));
}

#[test]
fn where_effects_run_the_figure_is_the_one_loop_and_holds_still_under_reduced_motion() {
    environment::set(Environment {
        material: false,
        translucent: true,
        effects: true,
        reduced_motion: false,
    });
    let mut rt = run(
        SignInHost::new(BRAND, false, SizeClass::Wide),
        view,
        WIDE,
        false,
    );
    settle(&mut rt);
    let loops = looping(&rt);
    assert!(!loops.is_empty(), "the figure does not travel");
    assert!(
        loops.iter().all(|k| k.starts_with(AMBIENT_WASH_KEY)),
        "{loops:?} loop outside the figure"
    );

    let mut host = SignInHost::new(BRAND, false, SizeClass::Wide);
    host.insets = Insets {
        reduced_motion: true,
        ..Insets::default()
    };
    let mut rt = run(host, view, WIDE, false);
    settle(&mut rt);
    environment::set(Environment::default());
    assert!(has(&rt, STILL_WASH_KEY), "the glow still draws");
    assert!(has(&rt, AMBIENT_WASH_KEY), "the figure still draws");
    assert!(
        looping(&rt).is_empty(),
        "something loops under reduced motion"
    );
}

#[test]
fn the_caption_band_spans_the_top_clear_of_the_caption_buttons() {
    let trailing = 138.0;
    let mut host = SignInHost::new(BRAND, false, SizeClass::Regular);
    host.insets = Insets {
        caption_trailing: trailing,
        ..Insets::default()
    };
    let mut rt = run(host, view, REGULAR, false);
    settle(&mut rt);
    let band = find(&rt, "signin-caption").rect;
    assert!(
        band[1].abs() < 0.5 && (band[2] - REGULAR.0).abs() < 0.5,
        "{band:?}"
    );
    let free = find(&rt, "signin-caption-free").rect;
    assert!(
        (free[0] + free[2] - (REGULAR.0 - trailing)).abs() < 0.5,
        "the free band runs under the caption buttons: {free:?}"
    );
    assert_eq!(find(&rt, SIGNIN_KEY).role, "main");
}

// Why: a native dialog's buttons are as wide as their labels; only a
// phone's span the page.
#[test]
fn at_regular_the_actions_are_as_wide_as_their_labels() {
    for (brand, dark) in matrix() {
        let mut host = SignInHost::new(brand, dark, SizeClass::Regular);
        host.stage = SignInStage::Instance {
            checking: false,
            problem: None,
        };
        let mut rt = run(host, view, REGULAR, dark);
        settle(&mut rt);
        let column = find(&rt, COLUMN_KEY).rect;
        for key in ["submit-address", "back"] {
            let button = find(&rt, key).rect;
            assert!(
                button[2] < column[2] / 2.0,
                "{key} spans {} of {}",
                button[2],
                column[2]
            );
        }
    }
}

// Why: the step's column is capped, not fixed: on a window narrower than
// the panel plus the column's measure it shrinks, so the column and its
// primary action stay inside the window.
#[test]
fn on_a_narrow_window_the_column_and_its_primary_action_stay_inside() {
    for (brand, dark) in matrix() {
        for window in [(860.0, 700.0), (1000.0, 760.0)] {
            let mut host = SignInHost::new(brand, dark, SizeClass::Regular);
            host.stage = SignInStage::Success {
                instance: "demo.systemprompt.io".to_owned(),
            };
            let mut rt = run(host, view, window, dark);
            settle(&mut rt);
            let inside = |key: &str| {
                let at = find(&rt, key).rect;
                assert!(
                    at[0] >= -0.5 && at[0] + at[2] <= window.0 + 0.5,
                    "{window:?}: {key} leaves the window: {at:?}"
                );
                at
            };
            let column = inside(COLUMN_KEY);
            let primary = inside("continue");
            assert!(column[2] > 0.0, "{window:?}: the column has no width");
            assert!(
                primary[0] + primary[2] <= column[0] + column[2] + 0.5,
                "{window:?}: the primary leaves the column"
            );
        }
    }
}

#[test]
fn the_brand_panel_holds_the_surfaces_figure_between_the_logo_and_the_pitch() {
    let mut rt = run(
        SignInHost::new(BRAND, false, SizeClass::Wide),
        view,
        WIDE,
        false,
    );
    settle(&mut rt);
    let panel = find(&rt, "signin-brand").rect;
    let figure = find(&rt, AMBIENT_WASH_KEY).rect;
    assert!(
        figure[0] >= panel[0] - 0.5 && figure[0] + figure[2] <= panel[0] + panel[2] + 0.5,
        "the figure leaves the panel: {figure:?} in {panel:?}"
    );
    let mark = find(&rt, "signin-mark").rect;
    let pitch = find(&rt, "pitch-head").rect;
    assert!(
        figure[1] >= mark[1] + mark[3] - 0.5 && figure[1] + figure[3] <= pitch[1] + 0.5,
        "the figure sits between the logo and the pitch"
    );
}

// Why: the splash's opening plays the mark's build once: the tile, the
// chevron and the slash land in turn, every piece is at rest by the time the
// name starts, and the name is at rest by the splash's end.
#[test]
fn the_opening_builds_the_mark_then_reveals_the_name() {
    use systemprompt_ui_views::components::mark_build::{
        BUILT, PIECES, Part, REST, TOTAL, frame, moment,
    };
    let t = systemprompt_ui_tour::probe::tokens(BRAND, false);
    let starts: Vec<f32> = PIECES.iter().map(|p| moment(*p).start).collect();
    assert!(starts.windows(2).all(|w| w[0] < w[1]), "{starts:?}");
    let name = moment(Part::Name);
    assert!(BUILT <= name.start && (name.end - TOTAL).abs() < 1e-4);
    for part in PIECES {
        assert_eq!(frame(t, part, name.start), REST, "{part:?} still moving");
        assert!(frame(t, part, 0.0).opacity < 1.0, "{part:?} starts built");
    }
    let hidden = frame(t, Part::Name, BUILT);
    assert!(
        (hidden.clip - 1.0).abs() < 1e-4,
        "the name shows before its moment"
    );
    assert_eq!(frame(t, Part::Name, TOTAL), REST);
}

// The wordmark stays whole inside the brand panel's content at the narrowest
// Regular window and at 800 wide, where it was cut off by its column.
#[test]
fn the_wordmark_fits_inside_the_brand_panel() {
    for (size, window) in [
        (SizeClass::Regular, (600.0, 700.0)),
        (SizeClass::Regular, (800.0, 700.0)),
        (SizeClass::Regular, REGULAR),
        (SizeClass::Wide, WIDE),
    ] {
        let mut rt = run(SignInHost::new(BRAND, false, size), view, window, false);
        settle(&mut rt);
        let content = find(&rt, "brand-content").rect;
        let mark = find(&rt, "signin-mark").rect;
        assert!(mark[2] > 0.0, "{window:?}: no wordmark");
        assert!(
            mark[0] + mark[2] <= content[0] + content[2] + 0.5,
            "{window:?}: the wordmark ends at {} past the panel's {}",
            mark[0] + mark[2],
            content[0] + content[2]
        );
    }
}

// Why: the splash the window opens on draws the mark's build and the name's
// reveal in its brand half, not a still wordmark, at Regular and Wide.
#[test]
fn the_brand_half_opens_with_the_mark_build() {
    for (brand, dark) in matrix() {
        for (size, window) in [(SizeClass::Regular, REGULAR), (SizeClass::Wide, WIDE)] {
            let mut rt = run(SignInHost::new(brand, dark, size), view, window, dark);
            settle(&mut rt);
            for key in [
                "signin-mark-mark-tile",
                "signin-mark-mark-chevron",
                "signin-mark-mark-slash",
                "signin-mark-name",
                "signin-mark-word",
            ] {
                assert!(has(&rt, key), "dark={dark} {size:?}: {key} is not drawn");
            }
            let panel = find(&rt, "signin-brand").rect;
            let emblem = find(&rt, "signin-mark").rect;
            assert!(emblem[0] >= panel[0] && emblem[0] + emblem[2] <= panel[0] + panel[2] + 0.5);
        }
    }
}
