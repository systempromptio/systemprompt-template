//! The signature moments (native bar section 4.2) and Fluent's transient
//! material, from the `scheme_tokens` in every brand and scheme and from the
//! element list: the wash is soft lights and one loop, gone under a scrim and
//! with effects off; the arrival glow is gone after `emphasis`; the sheen is
//! faint in dark; a flyout's material leaves nothing behind it legible.

use systemprompt_ui_components::effects::{self, Extras};
use systemprompt_ui_components::environment::{self, Environment};
use systemprompt_ui_components::theme::rune::{Cx, El, col};
use systemprompt_ui_components::theme::{Embedded, Tokens, UiTheme};

use crate::{element, opacity, runtime, scheme_tokens, settle, tokens_static};

const WASH: &str = "ambient-wash";
// Why: past these a transient surface lets the page's text read through.
const LEAST_TINT: f32 = 0.85;
// Why: a sheen that adds more light than this over a dark ground reads as a
// block over the label (NF-42).
const DARK_SHEEN_MAX: f32 = 0.12;

fn every() -> Vec<(String, &'static Tokens)> {
    let mut all = Vec::new();
    for brand in Embedded::ALL {
        for dark in [false, true] {
            all.push((
                format!("{} dark={dark}", brand.id()),
                UiTheme::embedded(brand).tokens(dark),
            ));
        }
    }
    all
}

fn effects_on() {
    environment::set(Environment::from_system(true, true, false, false, false));
}

fn effects_off() {
    environment::set(Environment::from_system(true, true, true, false, false));
}

#[test]
fn the_wash_is_not_drawn_with_effects_off_or_under_a_scrim() {
    let t = tokens_static();
    effects_off();
    assert!(effects::aurora(t, WASH).is_none());
    effects_on();
    assert!(effects::aurora(t, WASH).is_some());
    assert!(effects::aurora_with(t, WASH, &Extras { scrim: true }).is_none());
    assert!(effects::aurora_with(t, WASH, &Extras::default()).is_some());
    effects_off();
}

#[test]
fn the_wash_is_dimmer_in_dark_and_a_whisper_in_light() {
    for brand in Embedded::ALL {
        let theme = UiTheme::embedded(brand);
        let (light, dark) = (theme.tokens(false).effects, theme.tokens(true).effects);
        assert!(dark.wash_strength < light.wash_strength, "{}", brand.id());
        assert!(light.wash_strength <= 0.1, "{}", brand.id());
        assert!(dark.sheen_strength <= DARK_SHEEN_MAX, "{}", brand.id());
    }
}

fn wash_view(_: &(), cx: &mut Cx<()>) -> El {
    effects_on();
    let t = scheme_tokens(cx);
    col()
        .key("page")
        .child(effects::aurora(t, WASH).unwrap_or_else(|| col().key(WASH)))
}

#[test]
fn the_wash_is_three_lights_and_lays_no_aurora_slot() {
    let mut rt = runtime((), wash_view);
    settle(&mut rt);
    let wash = element(&rt, WASH);
    assert!(
        wash.loop_phase.is_some(),
        "the wash is the one loop: {wash:?}"
    );
    for n in 0..3 {
        let light = element(&rt, &format!("{WASH}-light-{n}"));
        assert!(light.loop_phase.is_none(), "light {n} loops on its own");
    }
    effects_off();
}

fn arrival_view(_: &(), cx: &mut Cx<()>) -> El {
    effects_on();
    let t = scheme_tokens(cx);
    effects::arrival(t, col().key("card"))
}

#[test]
fn the_arrival_glow_is_gone_after_emphasis() {
    let mut rt = runtime((), arrival_view);
    settle(&mut rt);
    let left = opacity(&rt, "arrival-glow");
    assert!(left < 0.01, "the glow still stands at {left}");
    effects_off();
}

#[test]
fn the_arrival_glow_is_a_tight_edge() {
    for (scheme, t) in every() {
        assert!(
            t.effects.glow_reach <= 6.0,
            "{scheme}: {}",
            t.effects.glow_reach
        );
        assert!(t.effects.glow_strength < 0.9, "{scheme}");
    }
}

#[test]
fn a_transient_surface_leaves_nothing_behind_it_legible() {
    for (scheme, t) in every() {
        assert!(
            t.material.overlay_tint >= LEAST_TINT,
            "{scheme}: {}",
            t.material.overlay_tint
        );
        assert!(
            t.material.overlay_blur > t.layout.space.lg,
            "{scheme}: blur {}",
            t.material.overlay_blur
        );
    }
}

#[test]
fn a_theme_follows_the_system_accent_only_where_it_says_so() {
    assert!(UiTheme::embedded(Embedded::Graphite).follows_system_accent());
    assert!(!UiTheme::embedded(Embedded::Systemprompt).follows_system_accent());
}
