//! Every named spring of both themes bakes to the same CSS easing in core's
//! sampler and in Rune's, sample for sample within 1e-3.
#![expect(clippy::expect_used, reason = "a test helper fails by panicking")]

use systemprompt_ui_theme::rune::Spring;
use systemprompt_ui_theme::source::{SpringName, spring_css_linear};
use systemprompt_ui_theme::{Embedded, UiTheme};

const TOLERANCE: f64 = 1e-3;

fn rune_samples(spring: Spring) -> (Vec<f64>, u32) {
    let (css, ms) = spring.css_linear();
    let inner = css.trim_start_matches("linear(").trim_end_matches(')');
    let samples = inner
        .split(',')
        .map(|s| s.parse::<f64>().expect("a number"))
        .collect();
    (samples, ms)
}

#[test]
fn core_and_rune_bake_the_same_easing() {
    for brand in Embedded::ALL {
        let springs = &UiTheme::embedded(brand).resolved().motion.springs;
        for name in SpringName::ALL {
            let decl = springs.get(*name);
            let ours = spring_css_linear(decl.duration, decl.bounce).expect("a valid spring");
            let (theirs, ms) = rune_samples(Spring {
                duration: decl.duration as f32,
                bounce: decl.bounce as f32,
            });
            let at = format!("{} {name}", brand.id());
            assert_eq!(ours.samples.len(), theirs.len(), "{at}: sample counts");
            for (index, (a, b)) in ours.samples.iter().zip(&theirs).enumerate() {
                assert!(
                    (a - b).abs() <= TOLERANCE,
                    "{at}: sample {index}: core {a}, Rune {b}"
                );
            }
            assert_eq!(ours.duration_ms, ms, "{at}: duration");
        }
    }
}
