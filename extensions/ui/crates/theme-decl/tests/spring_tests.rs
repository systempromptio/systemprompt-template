use systemprompt_theme_decl::{SpringError, spring_css_linear};

use super::rune_vectors::RUNE_EASINGS;

#[test]
fn samples_agree_with_the_toolkit_spring_at_its_sample_points() {
    for (duration, bounce, millis, expected) in RUNE_EASINGS {
        let easing = spring_css_linear(*duration, *bounce).expect("a valid spring");
        assert_eq!(easing.samples.len(), expected.len(), "{duration} {bounce}");
        assert_eq!(easing.duration_ms, *millis, "{duration} {bounce}");
        for (index, (got, want)) in easing.samples.iter().zip(expected.iter()).enumerate() {
            assert!(
                (got - want).abs() <= 1e-3 + 1e-9,
                "{duration} {bounce} sample {index}: {got} vs {want}"
            );
        }
    }
}

#[test]
fn every_easing_starts_at_zero_and_ends_at_one() {
    for (duration, bounce, _, _) in RUNE_EASINGS {
        let easing = spring_css_linear(*duration, *bounce).expect("a valid spring");
        assert_eq!(easing.samples.first(), Some(&0.0));
        assert_eq!(easing.samples.last(), Some(&1.0));
        let css = easing.css();
        assert!(
            css.starts_with("linear(0,") && css.ends_with(",1)"),
            "{css}"
        );
    }
}

#[test]
fn a_spring_without_bounce_rises_monotonically_and_settles() {
    for (duration, bounce) in [(0.5, 0.0), (0.2, 0.0), (0.35, -0.3), (0.6, -0.5)] {
        let easing = spring_css_linear(duration, bounce).expect("a valid spring");
        for pair in easing.samples.windows(2) {
            assert!(pair[1] + 1e-12 >= pair[0], "{duration} {bounce}: {pair:?}");
        }
        let settled = easing.samples[easing.samples.len() - 2];
        assert!(
            (1.0 - settled).abs() <= 0.005,
            "{duration} {bounce}: {settled}"
        );
    }
}

#[test]
fn a_bouncy_spring_overshoots_and_returns_within_the_settle_band() {
    let easing = spring_css_linear(0.5, 0.3).expect("a valid spring");
    let peak = easing.samples.iter().copied().fold(0.0, f64::max);
    assert!(peak > 1.0);
    let tail = easing.samples[easing.samples.len() - 2];
    assert!((1.0 - tail).abs() <= 0.005);
}

#[test]
fn invalid_springs_are_refused() {
    assert_eq!(spring_css_linear(0.0, 0.0), Err(SpringError::Duration(0.0)));
    assert_eq!(spring_css_linear(0.3, 1.0), Err(SpringError::Bounce(1.0)));
    assert!(matches!(
        spring_css_linear(f64::NAN, 0.0),
        Err(SpringError::Duration(_))
    ));
}
