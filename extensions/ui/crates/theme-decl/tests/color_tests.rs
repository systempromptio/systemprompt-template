use systemprompt_theme_decl::{AA_LARGE, AA_TEXT, Oklch, Rgba, contrast_ratio};

use super::parity_vectors::{CONTRAST, MIXES, TINTS, TOKEN_BYTES};

#[test]
fn every_site_token_converts_to_the_scripts_bytes() {
    for (color, bytes) in TOKEN_BYTES {
        assert_eq!(color.to_bytes(), *bytes, "{color:?}");
    }
}

#[test]
fn mixes_match_the_script_in_oklch_and_in_bytes() {
    for (first, share, second, mixed, bytes) in MIXES {
        let got = first.mix(*share, *second);
        assert!(
            (got.0 - mixed.0).abs() < 1e-12,
            "{first:?} {share} {second:?}: {got:?}"
        );
        assert!(
            (got.1 - mixed.1).abs() < 1e-12,
            "{first:?} {share} {second:?}: {got:?}"
        );
        assert!(
            (got.2 - mixed.2).abs() < 1e-9,
            "{first:?} {share} {second:?}: {got:?}"
        );
        assert_eq!(got.to_bytes(), *bytes, "{first:?} {share} {second:?}");
    }
}

#[test]
fn translucent_colours_composite_over_their_ground_like_the_script() {
    for (color, alpha, ground, bytes) in TINTS {
        let top = Rgba::from_oklch(*color, *alpha);
        assert_eq!(
            top.over(Rgba::opaque(*ground)).bytes(),
            *bytes,
            "{color:?} at {alpha}"
        );
    }
}

#[test]
fn contrast_matches_the_script() {
    for (fg, bg, ratio) in CONTRAST {
        let got = contrast_ratio(Rgba::opaque(*fg), Rgba::opaque(*bg));
        assert!(
            (got - ratio).abs() < 1e-12,
            "{fg:?} on {bg:?}: {got} vs {ratio}"
        );
    }
}

#[test]
fn contrast_known_answers() {
    let white = Rgba::opaque([255, 255, 255]);
    let black = Rgba::opaque([0, 0, 0]);
    assert!((contrast_ratio(white, black) - 21.0).abs() < 1e-9);
    assert!((contrast_ratio(black, white) - 21.0).abs() < 1e-9);
    assert!((contrast_ratio(white, white) - 1.0).abs() < 1e-12);
    let grey = Rgba::opaque([0x76, 0x76, 0x76]);
    assert!(contrast_ratio(grey, white) >= AA_TEXT);
    let lighter = Rgba::opaque([0x77, 0x77, 0x77]);
    assert!(contrast_ratio(lighter, white) < AA_TEXT);
    let large = Rgba::opaque([0x94, 0x94, 0x94]);
    assert!(contrast_ratio(large, white) >= AA_LARGE);
}

#[test]
fn a_translucent_foreground_is_measured_as_painted() {
    let white = Rgba::opaque([255, 255, 255]);
    let faint = Rgba {
        alpha: 0.0,
        ..Rgba::opaque([0, 0, 0])
    };
    assert!((contrast_ratio(faint, white) - 1.0).abs() < 1e-12);
    let half = Rgba {
        alpha: 0.5,
        ..Rgba::opaque([0, 0, 0])
    };
    let painted = half.over(white);
    assert_eq!(painted.bytes(), [128, 128, 128]);
    assert!((contrast_ratio(half, white) - contrast_ratio(painted, white)).abs() < 1e-12);
}

#[test]
fn out_of_gamut_colours_keep_lightness_and_hue() {
    let vivid = Oklch(0.7, 0.4, 145.0);
    assert!(!vivid.in_gamut());
    let fitted = vivid.fit_gamut();
    assert!(fitted.in_gamut());
    assert!((fitted.0 - 0.7).abs() < f64::EPSILON);
    assert!((fitted.2 - 145.0).abs() < f64::EPSILON);
    assert!(fitted.1 < 0.4);
}

#[test]
fn hex_carries_alpha_only_when_translucent() {
    let opaque = Rgba::opaque([0xF5, 0x16, 0x11]).hex();
    assert_eq!(opaque.strip_prefix('#'), Some("f51611"));
    let translucent = Rgba {
        alpha: 0.5,
        ..Rgba::opaque([0, 0, 0])
    }
    .hex();
    assert_eq!(translucent.strip_prefix('#'), Some("00000080"));
}
