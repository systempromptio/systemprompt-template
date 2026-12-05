//! The rest of the look: what a follow-up does reaches the composer's
//! delivery and is saved, reduce motion On or Off overrides the system's
//! setting in the drawn window, and Settings > Appearance draws no font
//! size, which this window cannot apply.

use systemprompt_models::session::run::Delivery;
use systemprompt_ui_tour::capture;
use systemprompt_ui_tour::cell::BRAND_SCHEME;
use systemprompt_ui_views::components::environment;
use systemprompt_ui_views::components::theme::rune::Runtime;
use systemprompt_ui_views::settings::{FollowUp, MotionPref, Pref, SettingsSection};

use super::super::layout::set_pref;
use super::super::look::SavedFollowUp;
use super::super::{Effect, LiveApp, view};
use super::signed_in;

fn drawn(app: LiveApp) -> Runtime<LiveApp> {
    capture::start(app, view::view, BRAND_SCHEME[0], (1000.0, 800.0))
}

fn has(rt: &Runtime<LiveApp>, key: &str) -> bool {
    rt.elements()
        .iter()
        .any(|e| !e.exiting && e.key.as_deref() == Some(key))
}

#[test]
fn a_follow_up_steers_by_default_and_queues_when_chosen() {
    let mut app = signed_in();
    assert_eq!(app.delivery(), Delivery::Steer);
    set_pref(&mut app, Pref::FollowUp(FollowUp::Queue));
    assert_eq!(app.delivery(), Delivery::Queue);
    assert!(matches!(
        &app.take_effects()[..],
        [Effect::SavePrefs(p)] if p.look.follow_up == SavedFollowUp::Queue
    ));
}

#[test]
fn reduce_motion_on_and_off_override_the_system() {
    let mut app = signed_in();
    set_pref(&mut app, Pref::ReduceMotion(MotionPref::On));
    // Why: discard-ok: drawing sets the environment, which is all this reads.
    let _on = drawn(app);
    assert!(
        !environment::get().effects,
        "On stills the signature moments"
    );
    let mut app = signed_in();
    set_pref(&mut app, Pref::ReduceMotion(MotionPref::Off));
    // Why: discard-ok: drawing sets the environment, which is all this reads.
    let _off = drawn(app);
    let env = environment::get();
    assert_eq!(
        env.effects, env.translucent,
        "Off runs them wherever the renderer can"
    );
}

#[test]
fn appearance_draws_zoom_motion_and_follow_up_but_no_font_size() {
    let mut app = signed_in();
    app.open_settings(Some(SettingsSection::Appearance));
    let rt = drawn(app);
    for key in ["zoom-control", "reduce-motion-control", "follow-up-control"] {
        assert!(has(&rt, key), "Appearance draws no {key}");
    }
    assert!(
        !has(&rt, "font-size-control"),
        "a font size this window cannot apply is drawn"
    );
}
