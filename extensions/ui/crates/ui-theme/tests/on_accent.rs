//! White text on the accent fill clears AA in every state a filled control
//! paints: the primary (submit) button at rest, under its sheen, hovered and
//! pressed, the contrast button, and the accent badge. The colours are the
//! ones rune-kit composites for those states, measured as WCAG ratios.

use systemprompt_ui_theme::rune::Color;
use systemprompt_ui_theme::{Embedded, UiTheme};

const AA_TEXT: f32 = 4.5;

fn encode(v: f32) -> f32 {
    if v <= 0.003_130_8 {
        v * 12.92
    } else {
        1.055f32.mul_add(v.powf(1.0 / 2.4), -0.055)
    }
}

fn decode(v: f32) -> f32 {
    if v <= 0.040_45 {
        v / 12.92
    } else {
        ((v + 0.055) / 1.055).powf(2.4)
    }
}

// Rune blends a translucent paint over an opaque backdrop as CSS does, in
// sRGB (the kit re-solves alpha for linear windows to the same result).
fn over(top: Color, bg: Color) -> Color {
    let mix = |t: f32, b: f32| decode(top.a.mul_add(encode(t), (1.0 - top.a) * encode(b)));
    Color {
        r: mix(top.r, bg.r),
        g: mix(top.g, bg.g),
        b: mix(top.b, bg.b),
        a: 1.0,
    }
}

fn luminance(c: Color) -> f32 {
    0.0722f32.mul_add(c.b, 0.2126f32.mul_add(c.r, 0.7152 * c.g))
}

fn ratio(fg: Color, bg: Color) -> f32 {
    let (a, b) = (luminance(fg), luminance(bg));
    let (hi, lo) = if a >= b { (a, b) } else { (b, a) };
    (hi + 0.05) / (lo + 0.05)
}

fn painted(brand: Embedded, dark: bool) -> Vec<(String, Color, Color)> {
    let c = UiTheme::embedded(brand).tokens(dark).kit.c;
    let submit = c.bg_icon_button_contrast;
    let mut out = Vec::new();
    let states = [
        ("rest", submit),
        ("hover", over(c.submit_hover, submit)),
        ("pressed", over(c.contrast_pressed, submit)),
    ];
    for (state, fill) in states {
        out.push((format!("submit {state}"), c.submit_fg, fill));
        out.push((
            format!("submit {state} under the sheen"),
            c.submit_fg,
            over(c.submit_highlight, fill),
        ));
        out.push((format!("submit icon {state}"), c.submit_icon, fill));
    }
    let contrast = c.bg_contrast;
    for (state, fill) in [
        ("rest", contrast),
        ("hover", over(c.contrast_hover, contrast)),
        ("pressed", over(c.contrast_pressed, contrast)),
    ] {
        out.push((format!("contrast {state}"), c.text_contrast, fill));
    }
    out.push(("accent badge".to_owned(), c.text_contrast, c.bg_accent));
    out
}

#[test]
fn on_accent_text_clears_aa_on_every_filled_state() {
    let mut short = Vec::new();
    for brand in Embedded::ALL {
        for dark in [false, true] {
            for (what, fg, bg) in painted(brand, dark) {
                let r = ratio(fg, bg);
                if r < AA_TEXT {
                    short.push(format!("{} dark={dark} {what}: {r:.2}", brand.id()));
                }
            }
        }
    }
    assert!(short.is_empty(), "below {AA_TEXT}:1: {short:#?}");
}

#[test]
fn the_primary_button_paints_the_accent_fill() {
    for brand in Embedded::ALL {
        for dark in [false, true] {
            let c = UiTheme::embedded(brand).tokens(dark).kit.c;
            assert_eq!(
                c.bg_icon_button_contrast,
                c.bg_accent,
                "{} dark={dark}",
                brand.id()
            );
        }
    }
}

const NON_TEXT: f32 = 3.0;

#[test]
fn an_off_switch_knob_stands_off_its_track_in_every_scheme() {
    for brand in Embedded::ALL {
        for dark in [false, true] {
            let c = UiTheme::embedded(brand).tokens(dark).kit.c;
            let r = ratio(c.knob, c.layer_04);
            assert!(
                r >= NON_TEXT,
                "{} dark={dark}: the off knob reaches {r:.2}:1 of its track",
                brand.id()
            );
        }
    }
}

#[test]
fn an_on_switch_knob_stands_off_its_accent_track_in_every_scheme() {
    for brand in Embedded::ALL {
        for dark in [false, true] {
            let c = UiTheme::embedded(brand).tokens(dark).kit.c;
            assert_eq!(c.knob_on, c.text_contrast, "{} dark={dark}", brand.id());
            let r = ratio(c.knob_on, c.bg_accent);
            assert!(
                r >= NON_TEXT,
                "{} dark={dark}: the on knob reaches {r:.2}:1 of its track",
                brand.id()
            );
        }
    }
}
