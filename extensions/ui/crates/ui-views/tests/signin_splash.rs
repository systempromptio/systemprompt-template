// The signed-out splash at Regular and Wide: the brand panel beside the
// step's column, the warm wash (the one looping element where the signature
// moments run, a still wash elsewhere), and the caption band clear of the
// caption buttons.

use systemprompt_ui_views::components::environment::{self, Environment};
use systemprompt_ui_views::components::theme::rune::Runtime;
use systemprompt_ui_views::frame::SizeClass;
use systemprompt_ui_views::signin::{
    AMBIENT_WASH_KEY, COLUMN_KEY, Insets, SIGNIN_KEY, STILL_WASH_KEY,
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
            assert!((0.42..=0.46).contains(&share), "the panel takes {share}");
            assert!(panel[0].abs() < 0.5, "the panel leads: {panel:?}");
            let column = find(&rt, COLUMN_KEY).rect;
            assert!(
                column[0] >= panel[0] + panel[2],
                "{column:?} beside {panel:?}"
            );
            for key in ["signin-mark", "pitch-head", "brand-foot"] {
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
        .filter_map(|e| e.key)
        .collect()
}

#[test]
fn with_effects_off_the_wash_is_still_and_nothing_loops() {
    environment::set(Environment::default());
    let mut rt = run(
        SignInHost::new(BRAND, false, SizeClass::Regular),
        view,
        REGULAR,
        false,
    );
    settle(&mut rt);
    assert!(has(&rt, STILL_WASH_KEY), "the still wash draws");
    assert!(
        !has(&rt, AMBIENT_WASH_KEY),
        "the aurora draws with effects off"
    );
    assert!(looping(&rt).is_empty(), "{:?} loops", looping(&rt));
}

#[test]
fn where_effects_run_the_aurora_is_the_one_loop_and_holds_still_under_reduced_motion() {
    environment::set(Environment {
        material: false,
        translucent: true,
        effects: true,
    });
    let mut rt = run(
        SignInHost::new(BRAND, false, SizeClass::Regular),
        view,
        REGULAR,
        false,
    );
    settle(&mut rt);
    assert_eq!(looping(&rt), vec![AMBIENT_WASH_KEY.to_owned()]);

    let mut host = SignInHost::new(BRAND, false, SizeClass::Regular);
    host.insets = Insets {
        reduced_motion: true,
        ..Insets::default()
    };
    let mut rt = run(host, view, REGULAR, false);
    settle(&mut rt);
    environment::set(Environment::default());
    assert!(has(&rt, STILL_WASH_KEY), "the wash still draws");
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
