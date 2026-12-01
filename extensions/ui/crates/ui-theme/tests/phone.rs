//! The phone's colour roles hold up in both brands and both schemes: text
//! tiers read on every surface they are drawn on, the send control's mark
//! reads on its fill, raised surfaces stand apart from the page, and an
//! avatar tint is stable for an id.

use systemprompt_ui_theme::rune::Color;
use systemprompt_ui_theme::{Embedded, PhoneColors, UiTheme};

const AA_TEXT: f32 = 4.5;
const LARGE_OR_GLYPH: f32 = 3.0;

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

fn each(mut check: impl FnMut(&str, &PhoneColors)) {
    for brand in Embedded::ALL {
        for dark in [false, true] {
            let at = format!("{} {}", brand.id(), if dark { "dark" } else { "light" });
            check(&at, &UiTheme::embedded(brand).tokens(dark).phone);
        }
    }
}

#[test]
fn text_tiers_read_on_every_surface() {
    let mut low = Vec::new();
    each(|at, p| {
        let surfaces = [
            ("canvas", p.canvas),
            ("grouped card", over(p.grouped_card, p.grouped_canvas)),
            ("raised", p.raised),
            ("user bubble", p.user_bubble),
            ("code band", p.code_band),
        ];
        for (name, bg) in surfaces {
            for (tier, fg, floor) in [
                ("text", p.text, AA_TEXT),
                ("body", p.text_body, AA_TEXT),
                ("secondary", p.text_secondary, AA_TEXT),
                ("tertiary", p.text_tertiary, LARGE_OR_GLYPH),
            ] {
                let got = ratio(over(fg, bg), bg);
                if got < floor {
                    low.push(format!("{at}: {tier} on {name} is {got:.2}, needs {floor}"));
                }
            }
        }
    });
    assert!(low.is_empty(), "{}", low.join("\n"));
}

#[test]
fn the_send_mark_reads_on_its_fill() {
    each(|at, p| {
        let got = ratio(p.send_fg, p.send_fill);
        assert!(got >= AA_TEXT, "{at}: send mark on its fill is {got:.2}");
    });
}

#[test]
fn raised_surfaces_and_marks_stand_apart() {
    each(|at, p| {
        assert_ne!(p.canvas, p.code_band, "{at}: code band is the page");
        assert!(p.hairline.a > 0.0, "{at}: the hairline is invisible");
        assert!(p.scrim.a > 0.0, "{at}: the scrim is invisible");
        assert!(
            ratio(p.signal, p.canvas) >= LARGE_OR_GLYPH,
            "{at}: the unread mark does not read on the page"
        );
        let tints: std::collections::BTreeSet<String> =
            p.avatars.iter().map(|c| format!("{c:?}")).collect();
        assert_eq!(
            tints.len(),
            p.avatars.len(),
            "{at}: two avatar tints are equal"
        );
    });
}

#[test]
fn an_avatar_tint_is_stable_for_an_id() {
    each(|at, p| {
        assert_eq!(p.avatar("agent-1"), p.avatar("agent-1"), "{at}");
        let spread: std::collections::BTreeSet<String> = ["a", "b", "c", "d", "e", "f", "g", "h"]
            .iter()
            .map(|id| format!("{:?}", p.avatar(id)))
            .collect();
        assert!(spread.len() > 2, "{at}: ids land on too few tints");
    });
}
